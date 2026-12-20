"""D12, CB-8's fade (Ruling LA (ac), 2026-12-20): the readings of the README's section 12, on `mrb_belts` dumps
(`MRB_FIELDS`, `MRB_STAGES`) of three builds of the `c0` arm: `base` (b68d6f6a, no CB-8), `old` (ac2d980b, CB-8 with D1's
ground `E` over 10 m alone) and `new` (the fade).

    py -3.11 -I fade.py far <base> <old> <new> <stem>...    # the finished world far from the zones, and CB-8's ground
    py -3.11 -I fade.py ground <fields> <stem>...           # CB-8's ground alone, on one build's dumps
    py -3.11 -I fade.py yardstick <base> <base c0+nf> <world>...   # far land moved by the folds switch on the base build
    py -3.11 -I fade.py lake <base> <old> <new> <stem>...   # lake cells and the largest new lake
    py -3.11 -I fade.py trace <fields> <stem>...            # why the largest lake stands where it does
    py -3.11 -I fade.py shade <base> <old> <new> <stem> <y0> <y1> <x0> <x1> <png>   # hillshade, base | old | new
    py -3.11 -I fade.py read <fields> <world>...           # CB-R2 (Hovius), coherence and cut on the drained CB-8 surface

`far`: distances are km from the nearest drawn zone cell (`.zone.u8`, Euclidean); "far" is over 20 km. On the
finished height (`.height.f32`, metres over the world's own sea, `.json`'s `sea` and `mpu`): the share of far land cells
moved over 1 m and over 20 m against `base`, read twice, in metres over each world's sea and in field units times
`base`'s metres per unit (the second takes the sea solve's shift out). On CB-8 alone (`.s5.f32` against `.s7.f32`, stage
5 and its erosion): the cells CB-8 moved, how many lie over 20 km out and the farthest; and the step across the edge of
its ground (4-neighbour pairs of land cells, one moved and one not) before and after, split near (20 km or less) and
far. Nothing here is engine code.
"""
import json
import os
import sys

import numpy as np
from scipy import ndimage as ndi

FAR_KM = 20.0


def load(d, stem, name, dtype="<f4"):
    a = np.fromfile(f"{d}/{stem}.{name}", dtype)
    return a


def shape(stem):
    """(gh, gw, cell km) of a `region<km>` window at 2 048 cells across (the harness's maps)."""
    km = float(stem.split("region")[1].split("_")[0])
    return 1311, 2048, km / 2048


def metres(d, stem):
    gh, gw, _ = shape(stem)
    j = json.load(open(f"{d}/{stem}.json"))
    h = load(d, stem, "height.f32").astype(float).reshape(gh, gw)
    return h, j["sea"], j["mpu"]


def dist_km(d, stem):
    gh, gw, c = shape(stem)
    z = load(d, stem, "zone.u8", np.uint8).reshape(gh, gw)
    return ndi.distance_transform_edt(z == 0) * c


def cb8_alone(d, stem, dist):
    """CB-8 alone, on stage 5 (`MRB_STAGES`: `.s5.f32` and `.s7.f32`, metres over the sea): the cells it moved, how many lie
    over 20 km from every zone and the farthest; the cut by distance band (cells, then p50, p99, max of |stage 5 - CB-8|,
    m); the change in cut across the 20 km line (4-neighbour land pairs with one cell on each side); and the step across
    the edge of its ground (land pairs, one moved and one not) before and after, near (20 km or less) and far."""
    gh, gw, _ = shape(stem)
    isfar = dist > FAR_KM
    s5 = load(d, stem, "s5.f32").astype(float).reshape(gh, gw)
    s7 = load(d, stem, "s7.f32").astype(float).reshape(gh, gw)
    moved = s7 != s5
    out = dict(cb8_moved=int(moved.sum()), cb8_moved_far=int((moved & isfar).sum()),
               cb8_farthest_km=round(float(dist[moved].max()), 1) if moved.any() else None)
    band = {}
    for lo, hi in ((0, 0), (0, 5), (5, 10), (10, 15), (15, 18), (18, 20), (20, 1e9)):
        sel = moved & (dist == 0) if hi == 0 else moved & (dist > lo) & (dist < hi) if lo == 0 else moved & (dist >= lo) & (dist < hi)
        if sel.any():
            cut = np.abs(s5 - s7)[sel]
            band["0" if hi == 0 else f"{lo:g}-{hi:g}"] = [int(sel.sum())] + [round(float(v), 1) for v in np.percentile(cut, (50, 99, 100))]
    out["cut_by_km"] = band
    ok, cut = s5 > 0, s5 - s7
    pairs = lambda dy, dx: ((slice(0, gh - dy), slice(0, gw - dx)), (slice(dy, gh), slice(dx, gw)))
    line = np.concatenate([np.abs(cut[a] - cut[b])[((dist[a] < FAR_KM) != (dist[b] < FAR_KM)) & ok[a] & ok[b]]
                           for a, b in (pairs(0, 1), pairs(1, 0))])
    out["across_20km_line"] = dict(pairs=int(line.size), cut_change_p50_p99_max=[round(float(v), 2) for v in np.percentile(line, (50, 99, 100))])
    for part, sel in (("near", ~isfar), ("far", isfar)):
        before, after = [], []
        for a, b in (pairs(0, 1), pairs(1, 0)):
            edge = (moved[a] != moved[b]) & ok[a] & ok[b] & sel[a] & sel[b]
            before.append(np.abs(s5[a] - s5[b])[edge])
            after.append(np.abs(s7[a] - s7[b])[edge])
        before, after = np.concatenate(before), np.concatenate(after)
        out[f"edge_{part}"] = (dict(pairs=int(before.size), before_p50_p99=[round(float(v), 1) for v in np.percentile(before, (50, 99))],
                                    after_p50_p99=[round(float(v), 1) for v in np.percentile(after, (50, 99))]) if before.size else None)
    return out


def far(base, old, new, *stems):
    for stem in stems:
        dist = dist_km(base, stem)
        isfar = dist > FAR_KM
        hb, sb, mb = metres(base, stem)
        land = isfar & ((hb - sb) * mb > 0)
        out = dict(stem=stem, far_land=int(land.sum()), sea=dict(base=sb))
        for tag, d in (("old", old), ("new", new)):
            h, s, m = metres(d, stem)
            over = np.abs((h - s) * m - (hb - sb) * mb)[land]
            units = np.abs(h - hb)[land] * mb
            out["sea"][tag] = s
            out[tag] = dict(moved_1m=round(float((over > 1).mean()), 4), moved_20m=round(float((over > 20).mean()), 4),
                            moved_1m_units=round(float((units > 1).mean()), 4), moved_20m_units=round(float((units > 20).mean()), 4),
                            p99_m=round(float(np.percentile(over, 99)), 1))
            out[tag].update(cb8_alone(d, stem, dist))
        print(json.dumps(out), flush=True)


def ground(d, *stems):
    """`cb8_alone` on one build's dumps (no base needed), e.g. the 3 200 km design worlds."""
    for stem in stems:
        print(json.dumps(dict(stem=stem, fields=d, **cb8_alone(d, stem, dist_km(d, stem)))), flush=True)


def yardstick(base, nf, *worlds):
    """The same far read between two arms of the base build, `c0` and `c0+nf` (folds off, no CB-8): how much far land
    moves when a belt switch is flipped with no erosion reaching it, the downstream rivers and the sea solve alone."""
    for world in worlds:
        dist = dist_km(base, f"{world}_c0")
        hb, sb, mb = metres(base, f"{world}_c0")
        hy, sy, my = metres(nf, f"{world}_c0+nf")
        land = (dist > FAR_KM) & ((hb - sb) * mb > 0)
        over = np.abs((hy - sy) * my - (hb - sb) * mb)[land]
        units = np.abs(hy - hb)[land] * mb
        print(json.dumps(dict(world=world, far_land=int(land.sum()), moved_1m=round(float((over > 1).mean()), 4), moved_20m=round(float((over > 20).mean()), 4),
                              moved_1m_units=round(float((units > 1).mean()), 4), moved_20m_units=round(float((units > 20).mean()), 4),
                              p99_m=round(float(np.percentile(over, 99)), 1))), flush=True)


def lake(base, old, new, *stems):
    for stem in stems:
        gh, gw, c = shape(stem)
        dist = dist_km(base, stem)
        w = {t: load(d, stem, "water.u8", np.uint8).reshape(gh, gw) == 2 for t, d in (("base", base), ("old", old), ("new", new))}
        out = dict(stem=stem, lake_cells={t: int(v.sum()) for t, v in w.items()})
        # The largest lake in `old` that is mostly new against `base`, and how much of it `new` keeps.
        lab, n = ndi.label(w["old"], structure=np.ones((3, 3)))
        best = None
        for k in range(1, n + 1):
            p = lab == k
            fresh = (p & ~w["base"]).sum()
            if best is None or fresh > best[1]:
                best = (k, fresh, p.sum())
        if best:
            p = lab == best[0]
            ys, xs = np.nonzero(p)
            out["old_largest_new_lake"] = dict(cells=int(best[2]), new_cells=int(best[1]), km2=round(float(best[2] * c * c)),
                                               rows=[int(ys.min()), int(ys.max())], cols=[int(xs.min()), int(xs.max())],
                                               dist_km_p50_max=[round(float(v), 1) for v in np.percentile(dist[p], (50, 100))],
                                               kept_in_new=round(float((p & w["new"]).sum() / p.sum()), 3))
        print(json.dumps(out), flush=True)


def trace(d, *stems):
    """Why the largest lake of one build's finished world stands where it does. (1) The finished world's classifier
    (`cartalith_civ::build_water_bodies`: a 4-neighbour priority flood seeded from the ocean, class 1, and the map edge;
    a lake where the fill stands over `LAKE_DEPTH`, 0.004 field units) is replayed on `.height.f32`, to show the lake is
    that rule's. (2) From each of the lake's cells, steepest descent (8 neighbours, diagonals at sqrt 2) on stage 5 and on
    CB-8's surface: which below-sea piece (4-connected cells at or under 0 m) it ends in, the ocean (the largest piece)
    or a hollow under the sea that is not the ocean; 0 is a pit or flat on land."""
    for stem in stems:
        trace_one(d, stem)


def trace_one(d, stem):
    import heapq
    from numba import njit

    @njit(cache=True)
    def flood4(h, seed):
        gh, gw = h.shape
        f = h.copy()
        done = np.zeros((gh, gw), np.bool_)
        pq = [(0.0, 0, 0)]
        pq.pop()
        for y in range(gh):
            for x in range(gw):
                if seed[y, x] or y == 0 or x == 0 or y == gh - 1 or x == gw - 1:
                    done[y, x] = True
                    heapq.heappush(pq, (f[y, x], y, x))
        while len(pq):
            v, y, x = heapq.heappop(pq)
            for dy, dx in ((0, -1), (0, 1), (-1, 0), (1, 0)):
                yy, xx = y + dy, x + dx
                if 0 <= yy < gh and 0 <= xx < gw and not done[yy, xx]:
                    done[yy, xx] = True
                    if f[yy, xx] <= v:
                        f[yy, xx] = v + 1e-6
                    heapq.heappush(pq, (f[yy, xx], yy, xx))
        return f

    @njit(cache=True)
    def descend(h, starts):
        gh, gw = h.shape
        ends = np.empty((len(starts), 2), np.int64)
        for k in range(len(starts)):
            y, x = starts[k]
            while h[y, x] > 0:
                by, bx, bs = -1, -1, 0.0
                for dy in range(-1, 2):
                    for dx in range(-1, 2):
                        yy, xx = y + dy, x + dx
                        if 0 <= yy < gh and 0 <= xx < gw and h[yy, xx] < h[y, x]:
                            sl = (h[y, x] - h[yy, xx]) / (1.4142135623730951 if dy != 0 and dx != 0 else 1.0)
                            if sl > bs:
                                by, bx, bs = yy, xx, sl
                if by < 0:
                    break
                y, x = by, bx
            ends[k, 0] = y
            ends[k, 1] = x
        return ends

    gh, gw, c = shape(stem)
    j = json.load(open(f"{d}/{stem}.json"))
    w = load(d, stem, "water.u8", np.uint8).reshape(gh, gw)
    f = load(d, stem, "height.f32").astype(np.float64).reshape(gh, gw)
    lab, n = ndi.label(w == 2, structure=np.ones((3, 3)))
    sizes = ndi.sum(np.ones(w.shape), lab, range(1, n + 1))
    lake = lab == int(np.argmax(sizes)) + 1
    fill = flood4(f, w == 1)
    pred = (fill - f > 0.004) & (f >= j["sea"])
    above = (w == 2) & (f >= j["sea"])
    ys, xs = np.nonzero(lake)
    out = dict(stem=stem, fields=d, lake_cells=int(lake.sum()), km2=round(float(lake.sum() * c * c)), rows=[int(ys.min()), int(ys.max())],
               cols=[int(xs.min()), int(xs.max())], spill_m=round(float((np.median(fill[lake]) - j["sea"]) * j["mpu"]), 1),
               depth_m_p50_max=[round(float(v), 1) for v in np.percentile((fill - f)[lake] * j["mpu"], (50, 100))],
               classifier_replayed=dict(predicted=int(pred.sum()), classified=int(above.sum()), both=int((pred & above).sum())))
    starts = np.stack([ys, xs], 1).astype(np.int64)
    for name in ("s5", "s7"):
        if not os.path.exists(f"{d}/{stem}.{name}.f32"):   # a run without `MRB_STAGES`
            continue
        h = load(d, stem, f"{name}.f32").astype(np.float64).reshape(gh, gw)
        pieces, k = ndi.label(h <= 0)
        ocean = int(np.argmax(ndi.sum(np.ones(h.shape), pieces, range(1, k + 1)))) + 1
        e = descend(h, starts)
        end = pieces[e[:, 0], e[:, 1]]
        hollows = {}
        for p in np.unique(end):
            if p not in (0, ocean):
                P = pieces == p
                hollows[int(p)] = dict(cells=int(P.sum()), deepest_m=round(float(h[P].min())), reached_by=int((end == p).sum()),
                                       finished_class=sorted(set(int(v) for v in np.unique(w[P]))))
        out[name] = dict(to_ocean=int((end == ocean).sum()), to_land_pit=int((end == 0).sum()), to_hollows=hollows)
    print(json.dumps(out), flush=True)


def shade_rgb(h, c_m):
    gy, gx = np.gradient(h, c_m)
    s = (-gx - gy) / np.sqrt(2) / np.sqrt(1 + gx ** 2 + gy ** 2)
    v = np.clip(0.55 + 2.5 * s, 0, 1)
    t = np.clip(h / 2500, 0, 1)
    rgb = np.stack([v * (150 + 80 * t), v * (170 + 40 * t), v * (120 + 60 * t)], -1)
    rgb[h <= 0] = (40, 70, 130)
    return rgb.astype(np.uint8)


def shade(base, old, new, stem, y0, y1, x0, x1, png):
    """The verifier's hillshade (`far_shade_base_vs_cb8.png`'s formula), base | old | new, white bars between."""
    from PIL import Image
    gh, gw, c = shape(stem)
    y0, y1, x0, x1 = int(y0), int(y1), int(x0), int(x1)
    cols = []
    for d in (base, old, new):
        h, s, m = metres(d, stem)
        cols.append(shade_rgb((h - s) * m, c * 1000)[y0:y1, x0:x1])
        cols.append(np.full((y1 - y0, 8, 3), 255, np.uint8))
    Image.fromarray(np.concatenate(cols[:-1], 1)).save(png)


def read(fields, *worlds):
    """CB-R2 per flank (Hovius, `hk.world_flanks`), coherence and the cut on the Rust's CB-8 surface (`.s7.f32`), drained
    (`cb8.drain`), as `cmp8.py run` reads its `rs7` column, without the Python run."""
    os.environ["CB5_FIELDS"] = fields
    os.environ.setdefault("CB5_OUT", os.path.join(fields, "out"))
    os.makedirs(os.environ["CB5_OUT"], exist_ok=True)
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import cmp8
    cb8 = cmp8.cb8
    for world in worlds:
        w, S5, S7r, rise_f, r, b = cmp8.arm_surfaces(world, "c0")
        g = cb8.hk.geometry(w, w.S3)
        free = cb8.free_mask(w)
        out = dict(world=world, fields=fields)
        for tag, S in (("rs5", S5), ("rs7", S7r)):
            hd, stuck = cb8.drain(w, S)
            cut = (S5 - hd)[free]
            rd = cb8.read.world(w, g, hd)
            out[tag] = dict(coh=rd.get("coh"), hk=cb8.hk.world_flanks(w, g, hd), cut=[round(float(v)) for v in np.percentile(cut, (10, 50, 90))], stuck=stuck)
        print(json.dumps(out, default=str), flush=True)


if __name__ == "__main__":
    {"far": far, "ground": ground, "yardstick": yardstick, "lake": lake, "trace": trace, "shade": shade, "read": read}[sys.argv[1]](*sys.argv[2:])
