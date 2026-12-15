"""Compiled twins of the slow loops the earlier prototypes share, so that a design can be tried on ten worlds in minutes.

    python fast.py <stem>      # self-check: every twin gives the same arrays as the original on one dumped world

Importing this module puts the twins in place of `stage3_drain.graded_fill`, `cb5_proto.flood`, `cb5_proto2.d8` and the
study's `measure.priority_flood_d8`, so `o8.py`'s code and its results stay exactly what was committed. Needs numba; it
is a speed-up only and no result depends on it. Must never change a result: the self-check compares bit for bit.
"""
import heapq
import math
import os
import sys

import numpy as np
from numba import njit
from scipy import ndimage as ndi

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HERE, "..", d) for d in ("causal-belts-cb5-o8-2026-12-15", "causal-belts-cb5-stage3-2026-12-15", "mountain-belt-study-2026-12-13/tools")]
import o8  # noqa: E402  the folds-first prototype this folder starts from
import measure  # noqa: E402  the study's DEM measurements
import stage3_drain as sd  # noqa: E402

p1, p2 = o8.p1, o8.p2
SLOW = dict(graded_fill=sd.graded_fill, flood=p1.flood, d8=p2.d8, pf=measure.priority_flood_d8)


def _seeds(sea, wrap):
    """Land cells where a flood starts: beside the sea or on an open map edge, in index order."""
    edge = np.zeros_like(sea)
    edge[0, :] = edge[-1, :] = True
    if not wrap:
        edge[:, 0] = edge[:, -1] = True
    return np.flatnonzero(((ndi.binary_dilation(sea, np.ones((3, 3), bool)) | edge) & ~sea).ravel())


@njit(cache=True)
def _graded(s, g, done, seeds, gh, gw, wrap, c):
    """`stage3_drain.graded_fill`'s loop: the heap holds (height, index), neighbours in the same order."""
    heap = [(s[seeds[0]], seeds[0])]
    heap.pop()
    for i in seeds:
        done[i] = 1
        heap.append((s[i], i))
    heapq.heapify(heap)
    while len(heap):
        f, i = heapq.heappop(heap)
        y, x = i // gw, i % gw
        for dy in (-1, 0, 1):
            for dx in (-1, 0, 1):
                if dy == 0 and dx == 0:
                    continue
                yy, xx = y + dy, x + dx
                if wrap:
                    xx %= gw
                if yy < 0 or yy >= gh or xx < 0 or xx >= gw:
                    continue
                j = yy * gw + xx
                if done[j]:
                    continue
                done[j] = 1
                s[j] = max(s[j], f + g[j] * (c * math.hypot(dy, dx)))
                heapq.heappush(heap, (s[j], j))
    return s


def graded_fill(S, sea, wrap, c, grade, noise):
    """Twin of `stage3_drain.graded_fill`."""
    g = (grade * (0.4 + 1.2 * noise)).ravel()
    return _graded(S.ravel().astype(float).copy(), g, sea.ravel().astype(np.uint8), _seeds(sea, wrap), *S.shape, wrap, c).reshape(S.shape)


@njit(cache=True)
def _flood(S, done, seeds, gh, gw, wrap, km2):
    """`cb5_proto.flood`'s loop: the heap holds (height, order of arrival, index)."""
    n = gh * gw
    fill, rec, acc = S.copy(), np.full(n, -1), np.zeros(n)
    order = np.empty(n, np.int64)
    k, cnt = 0, 0
    heap = [(S[seeds[0]], 0, seeds[0])]
    heap.pop()
    for i in seeds:
        done[i] = 1
        rec[i] = -2
        heap.append((S[i], cnt, i))
        cnt += 1
    heapq.heapify(heap)
    while len(heap):
        f, _, i = heapq.heappop(heap)
        order[k] = i
        k += 1
        y, x = i // gw, i % gw
        for dy in (-1, 0, 1):
            for dx in (-1, 0, 1):
                if dy == 0 and dx == 0:
                    continue
                yy, xx = y + dy, x + dx
                if wrap:
                    xx %= gw
                if yy < 0 or yy >= gh or xx < 0 or xx >= gw:
                    continue
                j = yy * gw + xx
                if done[j]:
                    continue
                done[j] = 1
                fill[j] = S[j] if S[j] > f else f
                rec[j] = i
                heapq.heappush(heap, (fill[j], cnt, j))
                cnt += 1
    for i in order[:k]:
        acc[i] = km2
    for i in order[:k][::-1]:
        if rec[i] >= 0:
            acc[rec[i]] += acc[i]
    return fill, acc, order[:k], rec


def flood(S, sea, wrap, cell_km2):
    """Twin of `cb5_proto.flood`."""
    fill, acc, order, rec = _flood(S.ravel().astype(float), sea.ravel().astype(np.uint8), _seeds(sea, wrap), *S.shape, wrap, cell_km2)
    return fill.reshape(S.shape), acc.reshape(S.shape), (order, rec)


@njit(cache=True)
def _steepest(S, land, gh, gw, wrap):
    """`cb5_proto2.d8`'s receiver: the first neighbour (same order) with the steepest fall, -1 at a pit or in the sea."""
    rec = np.full(gh * gw, -1)
    d = math.sqrt(2.0)
    for y in range(gh):
        for x in range(gw):
            i = y * gw + x
            if not land[i]:
                continue
            best = 0.0
            for dy in (-1, 0, 1):
                for dx in (-1, 0, 1):
                    if dy == 0 and dx == 0:
                        continue
                    yy, xx = y + dy, x + dx
                    if wrap:
                        xx %= gw
                    if yy < 0 or yy >= gh or xx < 0 or xx >= gw:
                        continue
                    j = yy * gw + xx
                    s = (S[i] - S[j]) / (d if dx and dy else 1.0)
                    if s > best:
                        best = s
                        rec[i] = j
    return rec


@njit(cache=True)
def _down(rec, order, acc):
    """Drained area passed down from the highest cell to the lowest."""
    for i in order:
        if rec[i] >= 0:
            acc[rec[i]] += acc[i]
    return acc


def d8(S, sea, wrap, cell_km2):
    """Twin of `cb5_proto2.d8`."""
    land = ~sea.ravel()
    rec = _steepest(S.ravel().astype(float), land, *S.shape, wrap)
    order = np.argsort(-S.ravel(), kind="stable")
    return rec, _down(rec, order[land[order]], np.where(land, cell_km2, 0.0)).reshape(S.shape)


@njit(cache=True)
def _pf(z, done, seeds, gh, gw):
    """`measure.priority_flood_d8`'s loop: the receiver is the cell the flood came from, 0.1 mm a step."""
    n = gh * gw
    rec, acc, order, k = np.full(n, -1), np.ones(n), np.empty(n, np.int64), 0
    heap = [(z[seeds[0]], seeds[0])]
    heap.pop()
    for i in seeds:
        done[i] = 1
        heapq.heappush(heap, (z[i], i))
    while len(heap):
        e, i = heapq.heappop(heap)
        order[k] = i
        k += 1
        y, x = i // gw, i % gw
        for dy in (-1, 0, 1):
            for dx in (-1, 0, 1):
                yy, xx = y + dy, x + dx
                if (dy == 0 and dx == 0) or yy < 0 or yy >= gh or xx < 0 or xx >= gw:
                    continue
                j = yy * gw + xx
                if not done[j]:
                    done[j] = 1
                    rec[j] = i
                    heapq.heappush(heap, (max(z[j], e + 1e-4), j))
    for i in order[:k][::-1]:
        if rec[i] >= 0:
            acc[rec[i]] += acc[i]
    return rec, acc


def pf(h):
    """Twin of `measure.priority_flood_d8`."""
    edge = np.zeros(h.shape, bool)
    edge[0, :] = edge[-1, :] = edge[:, 0] = edge[:, -1] = True
    z = h.ravel().astype(np.float64)
    rec, acc = _pf(z, np.zeros(z.size, np.uint8), np.flatnonzero(edge.ravel() | (z <= 0)), *h.shape)
    return rec.reshape(h.shape), acc.reshape(h.shape)


for mod in (sd, o8):
    mod.graded_fill = graded_fill
p1.flood, p2.d8, measure.priority_flood_d8 = flood, d8, pf


def main(stem):
    """The self-check."""
    w = sd.World(stem)
    S, sea = w.S3, w.S3 < 0
    g = np.full(S.shape, 0.5)
    a = [SLOW["graded_fill"](S, sea, w.wrap, w.c, g, w.noise)], [graded_fill(S, sea, w.wrap, w.c, g, w.noise)]
    for f, t in (("flood", flood), ("d8", d8)):
        r, q = SLOW[f](S, sea, w.wrap, w.c ** 2), t(S, sea, w.wrap, w.c ** 2)
        a[0].extend(r[:2])
        a[1].extend(q[:2])
    a[0].extend(SLOW["pf"](S[::2, ::2]))
    a[1].extend(pf(S[::2, ::2]))
    for k, (x, y) in enumerate(zip(*a)):
        assert np.array_equal(x, y), f"array {k} differs"
    print(f"{stem}: the compiled loops give the same {len(a[0])} arrays, bit for bit")


if __name__ == "__main__":
    main(sys.argv[1])
