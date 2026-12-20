"""Where the Python prototype and the Rust part on a real world at 1 600 and 800 km (cells finer than the network grid).

`cb8.run_erosion` erodes a window: the bounding box of the free cells and one cell more. Its network grid (`net_area`)
pads that window with copies of its edge rows and columns to whole blocks, so a block that straddles the window's edge
averages copies, and it clamps the interpolation and finds each off-ground block's nearest free block inside the window
alone. The build specification (study section 11.10, D7 and D8) says a block's height is the mean of its cells on the
map, and the Rust (`belt::dissect`) reads the whole map. This file runs the same erosion as `run_erosion` (the spec
`grow+K=2+D=0.5+keep=1+net=1.5625+smooth=1` only) on the whole map, with each part switchable:

    py -3.11 nocrop.py <world>_s<seed> <arm> [crop|map] [scipy|dijkstra]

`crop`: `cb8.run_erosion` itself. `map`: the whole map, blocks the mean of their cells on the map, the interpolation
clamped to the map's block grid; with `scipy` each off-ground block takes its nearest free block by
`ndi.distance_transform_edt` (the prototype's, and since the fix the Rust's `nearest_free`), with `dijkstra` by the
first Rust build's `nearest_free` (an 8-neighbour Dijkstra carrying each block's source, squared distance, ties to the
source reached first; README section 2). Prints the cell difference against the Rust's surface (`<stem>.s7.f32`) over
CB-8's ground. Nothing here is engine code.
"""
import heapq
import math
import sys

import numpy as np
from scipy import ndimage as ndi

import cmp8

cb8 = cmp8.cb8


def dijkstra_nearest(fb):
    """The Rust's `nearest_free`, block for block."""
    bh, bw = fb.shape
    near = np.full(fb.size, -1, np.int64)
    best = np.full(fb.size, np.iinfo(np.int64).max, np.int64)
    heap = []
    for b in np.flatnonzero(fb.ravel()):
        near[b], best[b] = b, 0
        heap.append((0, b))
    heapq.heapify(heap)
    while heap:
        d, b = heapq.heappop(heap)
        if d > best[b]:
            continue
        s = near[b]
        y, x = divmod(b, bw)
        for dy in (-1, 0, 1):
            for dx in (-1, 0, 1):
                if dy == 0 and dx == 0:
                    continue
                yy, xx = y + dy, x + dx
                if not (0 <= yy < bh and 0 <= xx < bw):
                    continue
                j = yy * bw + xx
                sy, sx = divmod(s, bw)
                dj = (yy - sy) ** 2 + (xx - sx) ** 2
                if dj < best[j]:
                    best[j], near[j] = dj, s
                    heapq.heappush(heap, (dj, j))
    return near


def net_map(h, fr, gh, gw, k, c, edt):
    """`net_area` with `smooth`, on the whole map: blocks from cell 0, a partial block the mean of its cells on the map."""
    bh, bw = -(-gh // k), -(-gw // k)
    H = np.pad(h.reshape(gh, gw), ((0, bh * k - gh), (0, bw * k - gw)), mode="constant", constant_values=np.nan)
    Hb = np.nanmean(H.reshape(bh, k, bw, k), axis=(1, 3)).ravel()
    cnt = np.zeros((bh, bw))
    np.add.at(cnt, (np.arange(gh)[:, None] // k, np.arange(gw)[None, :] // k), fr.reshape(gh, gw))
    Fb = (2 * cnt > k * k).ravel()
    order, rec = cb8._route(Hb, Fb, bh, bw)
    ab = cb8._area(order, rec, Fb, (k * c) ** 2).reshape(bh, bw)
    fb = Fb.reshape(bh, bw)
    if edt == "scipy":
        _, (iy, ix) = ndi.distance_transform_edt(~fb, return_indices=True)
        ab = ab[iy, ix]
    else:
        ab = ab.ravel()[dijkstra_nearest(fb)].reshape(bh, bw)
    sq = np.sqrt(ab)
    u = np.clip((np.arange(gh) + 0.5) / k - 0.5, 0, bh - 1)
    v = np.clip((np.arange(gw) + 0.5) / k - 0.5, 0, bw - 1)
    y0, x0 = np.floor(u).astype(int), np.floor(v).astype(int)
    y1, x1 = np.minimum(y0 + 1, bh - 1), np.minimum(x0 + 1, bw - 1)
    wy, wx = (u - y0)[:, None], (v - x0)[None, :]
    row = lambda y: sq[y][:, x0] * (1 - wx) + sq[y][:, x1] * wx  # noqa: E731
    return np.maximum(row(y0) * (1 - wy) + row(y1) * wy, 0.0).ravel() ** 2


def erode_map(w, S, rise, edt):
    """`run_erosion` for this spec on the whole map (the Rust's reading of D1-D11)."""
    free = cb8.free_mask(w)
    gh, gw = free.shape
    fr = free.ravel()
    c = w.c
    N, K, D, m = 120, 2.0, 0.5, 0.5
    dt = 1.0 / N
    up = np.where(free, rise, 0.0).ravel()
    h = S.ravel().astype(float) - up
    floor = np.where(fr, np.minimum(S.ravel(), cb8.FLOOR_M), -np.inf)
    sub = max(1, int(math.ceil(D * dt / c ** 2 / 0.2)))
    a_creep = D * dt / c ** 2 / sub
    k = int(round(1.5625 / c))
    for s in range(N):
        t = s * dt
        h = h + up * ((t + dt) - t)
        order, rec = cb8._route(h, fr, gh, gw)
        a = net_map(h, fr, gh, gw, k, c, edt) if k > 1 else cb8._area(order, rec, fr, c * c)
        h = cb8._incise(h, order, rec, a, K * dt, m, c, gw, np.ones(h.size), 0.0)
        for _ in range(sub):
            h = cb8._creep(h, fr, gh, gw, a_creep)
        h = np.maximum(h, floor)
    return h.reshape(gh, gw)


def main():
    world, arm = sys.argv[1], sys.argv[2]
    mode = sys.argv[3] if len(sys.argv) > 3 else "map"
    edt = sys.argv[4] if len(sys.argv) > 4 else "scipy"
    w, S5, S7r, rise_f, r, b = cmp8.arm_surfaces(world, arm)
    rel = lambda m: ((m / b["mpu"] + b["sea"]) - r["sea0"]) * r["mpu0"]  # noqa: E731
    back = lambda h: ((h / r["mpu0"] + r["sea0"]) - b["sea"]) * b["mpu"]  # noqa: E731
    Srel, rise = rel(S5), rise_f * r["mpu0"]
    W = cmp8.Same(w, Srel, rise)
    h = cb8.run_erosion(W, Srel, cmp8.SPEC, bare=Srel) if mode == "crop" else erode_map(W, Srel, rise, edt)
    h = back(h)
    ground = (w.E > cb8.E_TOE_M) & (Srel >= 0)
    ground[0, :] = ground[-1, :] = ground[:, 0] = ground[:, -1] = False
    d = np.abs(h - S7r)[ground]
    print(f"{world} {arm} {mode} {edt}: against the Rust, p50/p99/max m {[round(float(v), 3) for v in np.percentile(d, (50, 99, 100))]}", flush=True)


if __name__ == "__main__":
    main()
