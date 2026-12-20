"""CB-8 in Python (Ruling KX (c); study section 11.10, round 4's "Next" item 3, and section 11.8's row "Rock-aware erosion
does nothing"): does an erosion that grows a drainage network gather a smooth mountain flank into Hovius's outlet spacing
(CB-R2 at most 1.86), and bring coherence into the real span (0.18-0.60), at 800, 1 600 and 3 200 km? And does the rock
kernel inside today's dissection move anything (CB-C2 (d))?

    python cb8.py make <stem> <surface>...                       # round 4's surfaces for a world with none saved (800 km)
    python cb8.py run <stem> <surface> <erosion> [<erosion>...]  # one JSON line per eroded surface, on stdout
    python cb8.py reread <stem> <surface> <erosion>...           # the same line for a surface already eroded and saved
    python cb8.py rock <stem> <surface> <erosion> [<contrast> [<facies>]]   # CB-C2 (d): one JSON line
    python cb8.py sheet <name> <stem> <y,x> <arm>...             # frames/<name>.jpg (arm = <surface>@<erosion> or a surface)
    python cb8.py tab <jsonl>...                                 # the README's tables

A surface is `k6.py`'s arm (`none` the bare belt, `new+wide+wob=15+stiff=40[_k]` round 4's folds, draw k), saved by
round 4 as `f6_<stem>_<surface>.npz` in CB5_OUT. An erosion is a name and `+name=value` overrides of its constants:

- `sd`: the stand-in, `erode.dissect` (the engine's `orogen_dissect` at its defaults: K 0.03 a step, 24 steps, routing
  rebuilt every 4, area in cells). The baseline every number is compared with.
- `sp`: stream power, area in km2 and lengths in km, routing rebuilt every step, no uplift: `dh/dt = -K A^m S + D lap h`
  (Howard 1994's detachment-limited law with linear creep; Perron, Kirchner and Dietrich 2009 for the pair). With m = 0.5
  `K t` is a pure number and `D t` is km2. That does not make the cut the same at every scale: on ground where the flow
  has not gathered, a D8 cell drains a strip one cell wide, so its area halves with the cell (`cells.py`, README section 2).
- `grow`: the same erosion while the belt rises: every free cell starts on the belt-free ground (the surface less what the
  envelope, the fill and the folds added) and is lifted back to the surface at a steady rate over the run. Rivers set on
  the low ground keep their courses where they cut as fast as the belt rises and are captured where they do not (the
  antecedence and capture of Castelltort and Simpson 2006; divide migration, Willett et al. 2014).
- `widen`: `grow` with the belt widening: a cell starts to rise when the front reaches it, at run time `T0 (1 - E / E_ref)`
  (`E_ref` the crest within `REF_KM`), and rises to the surface by the end. Castelltort and Simpson 2006: a widening range
  incorporates the foreland's rivers, already joined, so the outlets' spacing grows with the half-width.

Constants (`+name=value`): `K` (K t, the whole run), `D` (D t, km2), `N` steps, `m`, `T0`, `lift` (share of the
removed height lifted back at the end as a smooth field, so the belt keeps its envelope; 0 off), `ac` (channel head
area, km2: under it no stream power, only creep; 0 off), `rough` (metres of smooth noise on the ground the belt rises
from, unit normal on a lattice `rk` km wide, hashed from the world seed; 0 off), `keep` (1: the folds and the
syncline fill stand from the start and only the envelope rises; 0: everything rises), `mfd` (added 2026-12-20 by the
thrust-sheet round: the area spread to every lower neighbour with this slope exponent, `_area_mfd`; 0 or absent: D8, as
every reading in this folder), `pre` (added the same day: this share of what rises stands from the start, so the first
rivers follow the belt's fall, not the belt-free ground's; 0 or absent: none), `lam` (added 2026-12-20 by the cell-size
round, `../causal-belts-cb8-cells-2026-12-20/`: no cell drains less than a strip `lam` km wide along its longest flow
path, `max(A, lam x l)` with `l` from `_flowlen`, so a slope where the flow has not gathered erodes the same at every
cell size not coarser than `lam`; 0 or absent: the plain area, as every reading in this folder). The same round added
`vf` (a valley floor: each cell takes the largest area within a disk `vf` km across, `floor_disk`), `net` (the area found
on a grid of `net` km cells anchored to the map's cell 0, every cell taking its block's, `net_area`: the network is the
same at every cell size not coarser than `net`, and at a cell of `net` km it is the identity), `smooth` (with `net`:
`A^m` interpolated between block centres, so no block edge shows as a step) and `share` (with `net`: the block's area
shared out by the cells' own, `share_area`). Its README keeps `net=1.5625+smooth=1` and reports `net`; `lam`, `vf` and
`share` were rejected there. 0 or absent: none of them, as every reading in this folder. An erosion `none` only
drains.

Must never: read a river the engine drew; move a cell outside the belt (the stand-in's pins: `E` at most 10 m, the sea,
the map's edge); move CB-R2's reader or its limit (1.86, Ruling KX); be read as engine code. Nothing here is engine code.
"""
import heapq
import json
import math
import os
import sys

import numpy as np
from numba import njit
from scipy import ndimage as ndi
from scipy.stats import spearmanr

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "causal-belts-cb6-folded-2026-12-19"))
import k6  # noqa: E402  (puts every earlier folder on the path: hk, cb6f, erode, folds, read, fast)

hk, erode, folds, read = k6.hk, k6.erode, k6.folds, k6.read
sd = k6.sd
E_TOE_M = erode.p1.E_TOE_M      # 10 m: the stand-in's pin, the belt's toe
FLOOR_M = 10.0                  # `OrogenTuning::floor_m`: the engine's dissection lowers no land cell under the sea plus this
# Every recorded arm names its K and D; N, m and T0 are these defaults (judgements: N where the synthetic flank's cut stops
# moving with more steps, `cells.py`; m the stand-in's 0.5; T0 leaves the last fifth of the run for the front to rise).
DEFAULTS = dict(
    sp=dict(K=2.0, D=0.0, N=60, m=0.5, T0=0.0, lift=0.0, ac=0.0, rough=0.0, rk=8.0, keep=0.0),
    grow=dict(K=4.0, D=0.0, N=120, m=0.5, T0=0.0, lift=0.0, ac=0.0, rough=0.0, rk=8.0, keep=0.0),
    widen=dict(K=4.0, D=0.0, N=120, m=0.5, T0=0.8, lift=0.0, ac=0.0, rough=0.0, rk=8.0, keep=0.0),
)
REF_KM = 150.0   # `widen`: the crest a cell is measured against lies within this distance (judgement: about two
                 # half-widths of the widest real bare flank read, Peru's 100 km)
LIFT_KM = 25.0   # `lift`: the removed height is smoothed over this before it is lifted back (judgement: wider than a
                 # valley, narrower than a flank)
ROUGH_SALT = 95  # `rough`'s noise salt, apart from round 4's 91 (`lic`) and 93 (`wob`)
FOLD_KM = 12.5   # `rock`: a fold's amplitude is the most fold height within one median spacing (round 4: 12.5 km)
KAPPA = dict(limestone=0.60, sandstone=0.80, shale=2.5)   # `geology::ROCK_PROPS`' kappa column (the engine's table)


def parse(spec):
    """(name, constants) of an erosion spec."""
    name, *parts = spec.split("+")
    prm = dict(DEFAULTS.get(name, {}))
    for p in parts:
        k, _, v = p.partition("=")
        prm[k] = float(v)
    return name, prm


@njit(cache=True)
def _route(h, free, gh, gw):
    """Receivers and a downstream-first order for the free cells. A priority flood from the fixed cells that touch a free
    cell gives every free cell a way out, closed hollows included (their fill height); each cell then drains to its
    steepest neighbour on the filled surface, or along the flood where the fill is flat. Returns (order, rec)."""
    n = gh * gw
    fill = h.copy()
    rec = np.full(n, -1, np.int64)
    done = np.zeros(n, np.uint8)
    order = np.empty(n, np.int64)
    heap = [(0.0, 0, 0)]
    heap.pop()
    cnt = 0
    for i in range(n):
        if free[i]:
            continue
        done[i] = 1
        y, x = i // gw, i % gw
        touch = False
        for dy in (-1, 0, 1):
            for dx in (-1, 0, 1):
                yy, xx = y + dy, x + dx
                if 0 <= yy < gh and 0 <= xx < gw and free[yy * gw + xx]:
                    touch = True
        if touch:
            heap.append((h[i], cnt, i))
            cnt += 1
    heapq.heapify(heap)
    k = 0
    while len(heap):
        f, _, i = heapq.heappop(heap)
        if free[i]:
            order[k] = i
            k += 1
        y, x = i // gw, i % gw
        for dy in (-1, 0, 1):
            for dx in (-1, 0, 1):
                if dy == 0 and dx == 0:
                    continue
                yy, xx = y + dy, x + dx
                if yy < 0 or yy >= gh or xx < 0 or xx >= gw:
                    continue
                j = yy * gw + xx
                if done[j]:
                    continue
                done[j] = 1
                fill[j] = h[j] if h[j] > f else f
                rec[j] = i
                heapq.heappush(heap, (fill[j], cnt, j))
                cnt += 1
    r2 = math.sqrt(2.0)
    for q in range(k):
        i = order[q]
        y, x = i // gw, i % gw
        best = 0.0
        for dy in (-1, 0, 1):
            for dx in (-1, 0, 1):
                if dy == 0 and dx == 0:
                    continue
                yy, xx = y + dy, x + dx
                if yy < 0 or yy >= gh or xx < 0 or xx >= gw:
                    continue
                j = yy * gw + xx
                s = (fill[i] - fill[j]) / (r2 if dx != 0 and dy != 0 else 1.0)
                if s > best:
                    best = s
                    rec[i] = j
    return order[:k], rec


@njit(cache=True)
def _area(order, rec, free, cell_km2):
    """Drained area in km2 along `rec`, upstream cells first."""
    a = np.where(free, cell_km2, 0.0)
    for q in range(len(order) - 1, -1, -1):
        i = order[q]
        if rec[i] >= 0 and free[rec[i]]:
            a[rec[i]] += a[i]
    return a


@njit(cache=True)
def _area_mfd(h, rec, free, cell_km2, gh, gw, p):
    """Drained area in km2 spread to every lower neighbour, each share `slope^p` over the sum (Freeman 1991's multiple
    flow directions; p 1.1 is his, recalled), on the surface drained by `_drain` (1 micrometre a cell, so every free cell
    has a strictly lower neighbour), highest cell first. Added 2026-12-20 (the thrust-sheet round, `+mfd=p`) to test
    whether spreading flow on hillslopes ends the grid dependence of section 5; never used without `mfd`. Must never
    move a height: it reads `h` and returns areas only."""
    fill = _drain(h, free, gh, gw, 1e-6)
    a = np.where(free, cell_km2, 0.0)
    r2 = math.sqrt(2.0)
    wts = np.zeros(8)
    nbr = np.zeros(8, np.int64)
    for i in np.argsort(-fill):
        if not free[i]:
            continue
        y, x = i // gw, i % gw
        tot, k = 0.0, 0
        for dy in (-1, 0, 1):
            for dx in (-1, 0, 1):
                if dy == 0 and dx == 0:
                    continue
                yy, xx = y + dy, x + dx
                if yy < 0 or yy >= gh or xx < 0 or xx >= gw:
                    continue
                j = yy * gw + xx
                s = (fill[i] - fill[j]) / (r2 if dx != 0 and dy != 0 else 1.0)
                if s > 0:
                    wts[k], nbr[k] = s ** p, j
                    tot += wts[k]
                    k += 1
        if k == 0:
            if rec[i] >= 0:
                a[rec[i]] += a[i]
            continue
        for q in range(k):
            a[nbr[q]] += a[i] * wts[q] / tot
    return a


@njit(cache=True)
def _flowlen(order, rec, free, c, gw):
    """The longest flow path, in km, from the divide to each free cell's downstream edge along `rec`, upstream cells
    first: a cell nothing drains into has its own length `c`; a receiver takes the longest of its donors' paths plus the
    step to it (`c`, or `c sqrt 2` on a diagonal). On a plane where the flow has not gathered, the k-th cell of a strip
    has area k c^2 and path k c, so `area / path` is the strip's width, the cell size. Added 2026-12-20 for `lam` (the
    cell-size round); never used without it. Must never move a height."""
    r2 = math.sqrt(2.0)
    ln = np.where(free, c, 0.0)
    for q in range(len(order) - 1, -1, -1):
        i = order[q]
        r = rec[i]
        if r >= 0 and free[r]:
            step = c if (i // gw == r // gw or i % gw == r % gw) else c * r2
            if ln[i] + step > ln[r]:
                ln[r] = ln[i] + step
    return ln


def net_area(h, fr, gh, gw, y0, x0, k, c, m=0.5, smooth=False):
    """`net`'s area: the drained area in km2 found on a grid `k` times coarser (`k c` km cells), each block the mean of
    its cells and free where most of its cells are, blocks anchored to the map's own cell 0 (`y0`, `x0` the window's
    corner), routed and summed as on the map itself (`_route`, `_area`); every cell takes its block's area. `smooth`
    (`+smooth=1`): each cell takes `A^m` interpolated bilinearly between block centres instead, so no block edge shows
    as a step in the cut (blocks off the belt first take their nearest free block's value, so a river's last block is
    not averaged with ground that has no area). Added 2026-12-20 (the cell-size round, `+net=<km>`); never used without
    it. Must never move a height."""
    py, px = y0 % k, x0 % k
    H = np.pad(h.reshape(gh, gw), ((py, (-(gh + py)) % k), (px, (-(gw + px)) % k)), mode="edge")
    F = np.pad(fr.reshape(gh, gw).astype(float), ((py, (-(gh + py)) % k), (px, (-(gw + px)) % k)), mode="constant")
    bh, bw = H.shape[0] // k, H.shape[1] // k
    Hb = H.reshape(bh, k, bw, k).mean((1, 3)).ravel()
    Fb = F.reshape(bh, k, bw, k).mean((1, 3)).ravel() > 0.5
    order, rec = _route(Hb, Fb, bh, bw)
    ab = _area(order, rec, Fb, (k * c) ** 2).reshape(bh, bw)
    if not smooth:
        return np.repeat(np.repeat(ab, k, 0), k, 1)[py:py + gh, px:px + gw].ravel()
    fb = Fb.reshape(bh, bw)
    if (~fb).any() and fb.any():
        _, (iy, ix) = ndi.distance_transform_edt(~fb, return_indices=True)
        ab = ab[iy, ix]
    am = ndi.zoom(ab ** m, k, order=1, mode="nearest", grid_mode=True)
    return (np.maximum(am, 0.0) ** (1.0 / m))[py:py + gh, px:px + gw].ravel()


def share_area(a, ab, gh, gw, y0, x0, k, m):
    """`share`: each cell's area for the stream-power law is its block's (`net_area`, `ab`) shared out by the cell's own
    area on the map's grid (`a`) so that the block's mean of `A^m`, which sets how fast it erodes, stays the block's:
    `A_i^m = A_block^m a_i^m / mean(a^m over the block)`. The network grid decides how much a block erodes; the map's own
    routing decides where in it. Added 2026-12-20 (the cell-size round, `+share=1`); never used without `net`."""
    py, px = y0 % k, x0 % k
    am = np.pad(a.reshape(gh, gw) ** m, ((py, (-(gh + py)) % k), (px, (-(gw + px)) % k)), mode="edge")
    bh, bw = am.shape[0] // k, am.shape[1] // k
    mean = am.reshape(bh, k, bw, k).mean((1, 3))
    mean = np.repeat(np.repeat(mean, k, 0), k, 1)[py:py + gh, px:px + gw].ravel()
    return (ab ** m * a ** m / np.maximum(mean, 1e-12)) ** (1.0 / m)


def floor_disk(vf, c):
    """`vf`'s footprint: the cells of a disk `vf` km across, `round(vf / c)` cells across (one cell where `vf` is the cell
    size or less, so the option does nothing there). Every cell in it takes the largest area found in it, so a river
    lowers a valley floor `vf` km wide on any cell size, the same volume per km of river. An even width sits half a cell
    off centre (scipy's origin), which moves a floor, not its width. Added 2026-12-20 (the cell-size round, `+vf=<km>`);
    never used without it."""
    n = max(1, int(round(vf / c)))
    k = np.arange(n) - (n - 1) / 2.0
    return k[:, None] ** 2 + k[None, :] ** 2 <= (n / 2.0) ** 2


@njit(cache=True)
def _incise(h, order, rec, a, kdt, m, c, gw, kap, ac):
    """One implicit stream-power step (Braun and Willett 2013, n = 1), downstream first: `K dt kappa A^m / L`, area in km2
    and the step to the receiver in km. Under the channel head area `ac` no stream power acts."""
    r2 = math.sqrt(2.0)
    for q in range(len(order)):
        i = order[q]
        r = rec[i]
        if r < 0 or a[i] < ac:
            continue
        L = c if (i // gw == r // gw or i % gw == r % gw) else c * r2
        f = kdt * kap[i] * a[i] ** m / L
        h[i] = (h[i] + f * h[r]) / (1.0 + f)
    return h


@njit(cache=True)
def _creep(h, free, gh, gw, a):
    """One explicit step of linear creep on the free cells, `a` = D dt / c^2 (at most 0.2). A neighbour off the map counts
    as the cell itself (no flux through the edge)."""
    out = h.copy()
    for i in range(gh * gw):
        if not free[i]:
            continue
        y, x = i // gw, i % gw
        s = 0.0
        for dy, dx in ((-1, 0), (1, 0), (0, -1), (0, 1)):
            yy, xx = y + dy, x + dx
            s += h[yy * gw + xx] if (0 <= yy < gh and 0 <= xx < gw) else h[i]
        out[i] = h[i] + a * (s - 4.0 * h[i])
    return out


@njit(cache=True)
def _drain(h, free, gh, gw, eps):
    """The late breach's stand-in (Barnes, Lehman and Mulla 2014's priority flood with an epsilon): from the fixed cells
    that touch a free cell, every free cell is raised, where it must be, to `eps` metres above the cell it is flooded
    from, so that each has a strictly lower neighbour and a plain D8 path leaves the belt. Raises only; lowers nothing."""
    n = gh * gw
    out = h.copy()
    done = np.zeros(n, np.uint8)
    heap = [(0.0, 0, 0)]
    heap.pop()
    cnt = 0
    for i in range(n):
        if free[i]:
            continue
        done[i] = 1
        y, x = i // gw, i % gw
        for dy in (-1, 0, 1):
            for dx in (-1, 0, 1):
                yy, xx = y + dy, x + dx
                if 0 <= yy < gh and 0 <= xx < gw and free[yy * gw + xx] and not (dy == 0 and dx == 0):
                    heap.append((out[i], cnt, i))
                    cnt += 1
                    break
    heapq.heapify(heap)
    while len(heap):
        f, _, i = heapq.heappop(heap)
        y, x = i // gw, i % gw
        for dy in (-1, 0, 1):
            for dx in (-1, 0, 1):
                if dy == 0 and dx == 0:
                    continue
                yy, xx = y + dy, x + dx
                if yy < 0 or yy >= gh or xx < 0 or xx >= gw:
                    continue
                j = yy * gw + xx
                if done[j]:
                    continue
                done[j] = 1
                if out[j] < f + eps:
                    out[j] = f + eps
                heapq.heappush(heap, (out[j], cnt, j))
                cnt += 1
    return out


DRAIN_EPS_M = 0.01   # 1 cm a cell: well above float32's step at 9 km (about 1 mm), well under any relief read


def drain(w, h):
    """`_drain` on the belt; (drained surface, share of belt cells whose plain D8 path ended inside the belt before)."""
    from fast import p2
    free = free_mask(w)
    belt = (w.E > E_TOE_M) & (w.S3 >= 0)
    rec, _ = p2.d8(h, h < 0, w.wrap, w.c ** 2)
    _, ex = hk.hov.exits(belt, rec)
    stuck = float((belt.ravel() & (ex < 0)).sum() / max(belt.sum(), 1))
    out = _drain(h.ravel().astype(float), free.ravel(), *h.shape, DRAIN_EPS_M).reshape(h.shape)
    return out, round(stuck, 3)


def free_mask(w):
    """The cells the stand-in moves: the belt (`E` over the toe) off the sea, and never the map's edge."""
    f = (w.E > E_TOE_M) & (w.S3 >= 0)
    f[0, :] = f[-1, :] = f[:, 0] = f[:, -1] = False
    return f


def base_of(w, S):
    """The belt-free ground under a surface: on old land the engine's join with no envelope (`World.join(L, 0)`); the
    surface itself elsewhere (cells the join did not make, which then only erode)."""
    return np.where(w.land0, w.join(w.L, np.zeros_like(w.E)), S)


def run_erosion(w, S, spec, kap=None, bare=None):
    """The surface after one erosion. `kap` (optional) multiplies the stream-power coefficient per cell (the rock).
    `bare`: the same world's surface without folds (`none`), which `keep` lifts instead of `S`."""
    name, p = parse(spec)
    if name == "sd":
        return sd_rock(w, S, kap) if kap is not None else erode.dissect(w, S)
    free = free_mask(w)
    ys, xs = np.nonzero(free)
    y0, y1, x0, x1 = ys.min() - 1, ys.max() + 2, xs.min() - 1, xs.max() + 2
    sub = (slice(y0, y1), slice(x0, x1))
    fr = free[sub].ravel()
    gh, gw = free[sub].shape
    c = w.c
    h = S[sub].ravel().astype(float).copy()
    kp = np.ones(h.size) if kap is None else kap[sub].ravel().astype(float)
    N = int(p["N"])
    dt = 1.0 / N
    U = np.zeros(h.size)
    t0 = np.zeros(h.size)
    if name in ("grow", "widen"):
        # `keep`: the folds and their fill stand from the start and only what the envelope added rises, so water set
        # in the synclines stays there; without it the folds rise with the belt and the rivers cross them.
        lifted = bare if p["keep"] > 0 else S
        base = base_of(w, lifted)
        if p["rough"] > 0:   # km-scale relief on the ground the belt rises from, so its first rivers wander and join
            base = base + p["rough"] * k6.cb6f.value_noise(w, p["rk"], ROUGH_SALT)
        up = np.where(free, np.maximum(lifted - base, 0.0), 0.0)
        if name == "widen":
            r = int(round(REF_KM / c))
            ref = ndi.maximum_filter(np.maximum(w.E, 0), size=2 * r + 1, mode="nearest")
            t0 = (p["T0"] * np.clip(1 - np.maximum(w.E, 0) / np.maximum(ref, 1.0), 0, 1))[sub].ravel()
        up = up[sub].ravel() * (1.0 - p.get("pre", 0.0))   # `pre`: that share of the rise stands from the start
        U = up / (1.0 - t0)          # metres per unit run time once the cell has started to rise
        h = h - up
    # The engine's floor (`orogen_dissect`, `OrogenTuning::floor_m`): no land cell is cut below the sea plus 10 m, so the
    # land mask does not move; a river graded to a sea cell would otherwise cut its lower course below the sea.
    floor = np.where(fr, np.minimum(S[sub].ravel(), FLOOR_M), -np.inf)
    sub_steps = max(1, int(math.ceil(p["D"] * dt / c ** 2 / 0.2)))
    a_creep = p["D"] * dt / c ** 2 / sub_steps
    for s in range(N):
        t = s * dt
        if U.any():
            h = h + U * np.maximum(0.0, (t + dt) - np.maximum(t, t0))   # the share of this step after the cell's onset
        order, rec = _route(h, fr, gh, gw)
        a = _area_mfd(h, rec, fr, c * c, gh, gw, p["mfd"]) if p.get("mfd", 0) > 0 else _area(order, rec, fr, c * c)
        if p.get("lam", 0) > 0:   # the cell-size round: a strip at least `lam` km wide (`_flowlen`)
            a = np.maximum(a, p["lam"] * _flowlen(order, rec, fr, c, gw))
        if p.get("vf", 0) > 0:    # the cell-size round: a valley floor `vf` km wide (`floor_disk`)
            a = ndi.maximum_filter(a.reshape(gh, gw), footprint=floor_disk(p["vf"], c), mode="nearest").ravel()
        if p.get("net", 0) > 0 and int(round(p["net"] / c)) > 1:   # the cell-size round: the network on `net` km cells
            ab = net_area(h, fr, gh, gw, y0, x0, int(round(p["net"] / c)), c, p["m"], p.get("smooth", 0) > 0)
            if p.get("share", 0) > 0:   # the block's erosion spread over its cells by their own area (`share`)
                ab = share_area(a, ab, gh, gw, y0, x0, int(round(p["net"] / c)), p["m"])
            a = ab
        h = _incise(h, order, rec, a, p["K"] * dt, p["m"], c, gw, kp, p["ac"])
        if p["D"] > 0:
            for _ in range(sub_steps):
                h = _creep(h, fr, gh, gw, a_creep)
        h = np.maximum(h, floor)
    out = S.astype(float).copy()
    out[sub] = h.reshape(gh, gw)
    if p["lift"] > 0:
        lost = np.where(free, S - out, 0.0)
        sm = ndi.gaussian_filter(lost, LIFT_KM / c, mode="nearest") / np.maximum(ndi.gaussian_filter(free.astype(float), LIFT_KM / c, mode="nearest"), 1e-6)
        out = np.where(free, out + p["lift"] * sm, out)
    return out


@njit(cache=True)
def _incise_sd(h, order, rec, acc, pinned, gw, steps, kap):
    """`erode._incise` with the coefficient times `kap` (the rock): the engine's `stream_power_kernel_rock_refreshed`
    inside `orogen_dissect`, with the rock map held still (no contact is crossed; an upper bound on what rock can do)."""
    for _ in range(steps):
        for i in order:
            r = rec[i]
            if r < 0 or pinned[i]:
                continue
            far = 1.0 if (i // gw == r // gw or i % gw == r % gw) else 1.4142135623730951
            c = erode.K * kap[i] * acc[i] ** erode.M / far
            h[i] = (h[i] + c * h[r]) / (1 + c)
    return h


def sd_rock(w, S, kap):
    """`erode.dissect` with the rock in the coefficient."""
    h, sea = S.ravel().copy(), (w.S3 < 0)
    pinned = ((w.E <= E_TOE_M) | sea).ravel()
    k = kap.ravel().astype(float)
    for _ in range(erode.STEPS // erode.EVERY):
        F, acc, (order, rec) = erode.fast.flood(h.reshape(S.shape), sea, w.wrap, 1.0)
        down, _ = erode.p2.d8(F, ~sea, w.wrap, 1.0)
        rec = np.where(down.ravel() >= 0, down.ravel(), rec)
        h = _incise_sd(h, order, rec, erode.p1_area(order, rec), pinned, S.shape[1], erode.EVERY, k)
    return h.reshape(S.shape)


def load(stem, surface):
    """(world, its saved surface, its fold field)."""
    w = folds.stage3(stem)
    z = np.load(f"{sd.OUT}/f6_{stem}_{surface}.npz")
    return w, z["S"].astype(float), z["fold"].astype(float)


def make(stem, *surfaces):
    """Round 4's surfaces (and the bare one) for a world that has none saved, as `k6.main` builds them, without reading."""
    w = folds.stage3(stem)
    g0 = k6.hov.flank.geometry(w, w.S3)
    for arm in surfaces:
        S, fold, _ = k6.build(w, g0, arm)
        np.savez_compressed(f"{sd.OUT}/f6_{stem}_{arm}.npz", S=S.astype(np.float32), fold=fold.astype(np.float32), S3=w.S3.astype(np.float32))
        print(f"made {stem} {arm}", flush=True)


def shares(w, g):
    """Each flank's folded share of its own ground (`k6.main`'s rule)."""
    built = np.isin(w.zone[g["cy"], g["cx"]], read.BUILT)
    own = ~np.isnan(g["wfd"])
    return {f"{k}{s}": round(float(built[v].mean()), 2) for k in np.unique(g["m"]) for s in "+-"
            if (v := own & (g["m"] == k) & ((g["rel"] > 0) == (s == "+")) & (g["rel"] != 0)).any()}


def run(stem, surface, *specs):
    """Erodes one surface by each erosion, saves it as `<surface>@<erosion>` and prints its JSON line."""
    w, S, fold = load(stem, surface)
    bare = np.load(f"{sd.OUT}/f6_{stem}_none.npz")["S"].astype(float)
    g = hk.geometry(w, w.S3)
    share = shares(w, g)
    free = free_mask(w)
    for spec in specs:
        h, stuck = drain(w, S if spec == "none" else run_erosion(w, S, spec, bare=bare))
        tag = f"{surface}@{spec}"
        np.savez_compressed(f"{sd.OUT}/f6_{stem}_{tag}.npz", S=h.astype(np.float32), fold=fold.astype(np.float32), S3=w.S3.astype(np.float32))
        cut = (S - h)[free]
        keep = float(np.percentile(h[free], 95) / max(np.percentile(S[free], 95), 1e-6))
        out = dict(world=stem.replace("_c0+nf", ""), surface=surface, erosion=spec, **read.world(w, g, h),
                   hk=hk.world_flanks(w, g, h), folded=share,
                   cut=[round(float(v)) for v in np.percentile(cut, (10, 50, 90))], p95_kept=round(keep, 3), stuck=stuck)
        print(json.dumps(out), flush=True)


def reread(stem, surface, *specs):
    """`run`'s JSON line for eroded surfaces already saved (drained) as `<surface>@<erosion>`, without eroding again. The
    share of the belt that drained into pits before the drain is not known from the saved surface, so `stuck` is left
    out (never a plausible 0)."""
    w, S, fold = load(stem, surface)
    g = hk.geometry(w, w.S3)
    share = shares(w, g)
    free = free_mask(w)
    for spec in specs:
        h = np.load(f"{sd.OUT}/f6_{stem}_{surface}@{spec}.npz")["S"].astype(float)
        cut = (S - h)[free]
        keep = float(np.percentile(h[free], 95) / max(np.percentile(S[free], 95), 1e-6))
        out = dict(world=stem.replace("_c0+nf", ""), surface=surface, erosion=spec, **read.world(w, g, h),
                   hk=hk.world_flanks(w, g, h), folded=share,
                   cut=[round(float(v)) for v in np.percentile(cut, (10, 50, 90))], p95_kept=round(keep, 3))
        print(json.dumps(out), flush=True)


def rock(stem, surface, spec="sd", contrast="0.5", facies="limestone"):
    """CB-C2 (d) on one world: the erosion run rock-blind and with a rock map whose contacts follow the folds (crests, where
    the fold stands at half its local amplitude or more, expose the competent member; the rest of the fold ground the weak
    shale, as CB-C2 (c) asks of stage 6), kappa^c in the coefficient, rock-blind outside the fold ground. Read inside the
    fold ground: Spearman rho of kappa against the depth cut, against the cut the rock added (rock minus blind), and B1''s
    form (strength against the change in 9 x 9 relief); each with the rock map permuted."""
    w, S, fold = load(stem, surface)
    c = float(contrast)
    fz = np.isin(w.zone, read.FOLDED) & free_mask(w)
    amp = ndi.maximum_filter(fold, size=2 * int(round(FOLD_KM / w.c)) + 1)
    crest = fz & (amp > 0) & (fold >= 0.5 * amp)
    kappa = np.where(crest, KAPPA[facies], KAPPA["shale"])
    kap = np.where(fz, kappa ** c, 1.0)
    bare = np.load(f"{sd.OUT}/f6_{stem}_none.npz")["S"].astype(float)
    hb = drain(w, run_erosion(w, S, spec, bare=bare))[0]
    hr = drain(w, run_erosion(w, S, spec, kap, bare=bare))[0]
    cut_b, cut_r = (S - hb)[fz], (S - hr)[fz]
    rel = lambda h: ndi.maximum_filter(h, 9) - ndi.minimum_filter(h, 9)  # noqa: E731
    d_rel = (rel(hr) - rel(hb))[fz]
    kz = kappa[fz]
    perm = np.random.default_rng(20261220).permutation(kz)
    rho = lambda a, b: round(float(spearmanr(a, b)[0]), 3)  # noqa: E731
    out = dict(world=stem.replace("_c0+nf", ""), surface=surface, erosion=spec, contrast=c, facies=facies, cells=int(fz.sum()),
               crest_share=round(float(crest[fz].mean()), 3),
               rho_cut=rho(kz, cut_r), rho_cut_perm=rho(perm, cut_r),
               rho_dcut=rho(kz, cut_r - cut_b), rho_dcut_perm=rho(perm, cut_r - cut_b),
               rho_strength_drelief=rho(-kz, d_rel), rho_strength_drelief_perm=rho(-perm, d_rel),
               cut_blind_p50=[round(float(np.median(cut_b[kz == v]))) for v in (KAPPA[facies], KAPPA["shale"])],
               cut_rock_p50=[round(float(np.median(cut_r[kz == v]))) for v in (KAPPA[facies], KAPPA["shale"])])
    print(json.dumps(out), flush=True)


def sheet(name, stem, at, *arms):
    """`sheet2.py`'s sheet, written to this folder: x1 and an x4 window, with and without rivers, one column an arm."""
    from PIL import Image
    import frames   # the committed renderer (`causal-belts-cb6-shapes-2026-12-15/frames.py`)
    tag = stem.replace("_c0+nf", "")
    c = float(tag[6:].split("_")[0]) / 2048
    S = {a: frames.surface(stem, a) for a in arms}
    gh, gw = S[arms[0]][0].shape
    y, x = (int(v) for v in at.split(","))
    rows = []
    for win, z in (((0, gh, 0, gw), "x1"), ((y, y + gh // 4, x, x + gw // 4), "x4")):
        for riv in (False, True):
            rows.append([frames.tile(frames.panel(v[0], c, win, riv), f"{tag} {a}, {z}" + (", rivers" if riv else "")) for a, v in S.items()])
    W = sum(t.width + 6 for t in rows[0])
    im = Image.new("RGB", (W, sum(r[0].height + 6 for r in rows)), "white")
    yy = 0
    for r in rows:
        for i, t in enumerate(r):
            im.paste(t, (i * (t.width + 6), yy))
        yy += r[0].height + 6
    os.makedirs(f"{HERE}/frames", exist_ok=True)
    im.save(f"{HERE}/frames/{name}.jpg", quality=70, optimize=True)


def tab(*files):
    """Per erosion: bare and folded flanks over 1.86 / read, Hovius p50 / max, coherence p50 (min-max), cut; then per
    world and scale."""
    rows = [json.loads(l) for f in files for l in open(f) if l.startswith("{")]
    q = lambda v, p: round(float(np.percentile(v, p)), 2) if len(v) else None  # noqa: E731
    by = {}
    for r in rows:
        key = (r["surface"].split("_")[0], r["erosion"])
        by.setdefault(key, []).append(r)
    print("| surface | erosion | surfaces | bare flanks over 1.86 / read | bare p50 / max | folded over / read | folded p50 / max | coherence p50 (min-max) | cut p50 / p90 m (median) | p95 kept |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for (s, e), rs in sorted(by.items()):
        ba = [v[1] for r in rs for k, v in r["hk"].items() if v[1] is not None and r["folded"].get(k, 0) < 0.5]
        fo = [v[1] for r in rs for k, v in r["hk"].items() if v[1] is not None and r["folded"].get(k, 0) >= 0.5]
        coh = [r["coh"] for r in rs if r.get("coh") is not None]
        print(f"| {s} | {e} | {len(rs)} | {sum(x > 1.86 for x in ba)} / {len(ba)} | {q(ba, 50)} / {max(ba) if ba else None} | "
              f"{sum(x > 1.86 for x in fo)} / {len(fo)} | {q(fo, 50)} / {max(fo) if fo else None} | "
              f"{q(coh, 50)} ({min(coh) if coh else None}-{max(coh) if coh else None}) | "
              f"{q([r['cut'][1] for r in rs], 50)} / {q([r['cut'][2] for r in rs], 50)} | {q([r['p95_kept'] for r in rs], 50)} |")
    print()
    print("| world | surface | erosion | coherence | flanks: Hovius (outlets), b = bare, over 1.86 marked * |")
    print("|---|---|---|---|---|")
    for r in sorted(rows, key=lambda r: (r["world"], r["surface"], r["erosion"])):
        fl = " ".join(f"{k}{'b' if r['folded'].get(k, 0) < 0.5 else ''} {v[1]}{'*' if v[1] > 1.86 else ''} ({v[0]})"
                      for k, v in sorted(r["hk"].items()) if v[1] is not None)
        print(f"| {r['world']} | {r['surface']} | {r['erosion']} | {r.get('coh')} | {fl} |")


if __name__ == "__main__":
    {"make": make, "run": run, "reread": reread, "rock": rock, "sheet": sheet, "tab": tab}[sys.argv[1]](*sys.argv[2:])
