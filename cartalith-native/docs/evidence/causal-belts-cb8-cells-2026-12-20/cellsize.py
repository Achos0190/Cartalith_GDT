"""CB-8's erosion at two cell sizes (Fable's advice item 1, 2026-12-20, pending the owner): does an erosion cut as deep,
and draw the same network, when the same relief in km is drawn on cells half as wide? CB-8's candidate does not: on
`cells.py`'s synthetic flank every erosion tried cut 0.55-0.75 as deep at half the cell size
(`../causal-belts-cb8-erosion-2026-12-20/README.md` section 5).

    python cellsize.py syn <erosion>...                  # the synthetic flank at 1.5625, 0.78125 and 0.390625 km
    python cellsize.py twox <stem> <surface> <erosion>... # a world's surface eroded on its own cells and on cells half
                                                          # as wide; both read on its own grid
    python cellsize.py tab <jsonl>...                    # the README's tables

An erosion is `cb8.py run`'s spec (`grow+K=2+D=0.5+keep=1` is CB-8's candidate; `+lam=<km>` is this round's floor on
the area, `cb8._flowlen`; `+ac=<km2>` the channel head area under which only creep acts; `+net=<km>` the area found on a
fixed km grid, `cb8.net_area`, with `+smooth=1` interpolated between its blocks; `+vf`, `+share`: `cb8.py`'s docstring).

**Why the candidate depends on the cell.** On a slope where the flow has not gathered, a D8 cell drains a strip one
cell wide, so its area `A = c l` (`l` the flow path from the divide) halves when the cell does, and the cut with it
(`cb8.py`'s docstring; the cause measured in `cells.py`). This round's first fix, `lam`: the area a cell erodes with is
`max(A, lam l)`, a strip `lam` km wide at every cell size not coarser than `lam` (the area per unit contour width, `A / c`,
which is `l` on such a strip: Dietrich et al. 1993's form of the channel-initiation threshold). It cures a plane and not
a noisy flank, where the flow gathers into channels one cell wide: the other half of the cause. The fix kept, `net`, finds
the whole network on a fixed km grid (README sections 2 and 3).

**How the two cell sizes are made.** The fine surface is the coarse one upsampled by bilinear interpolation, cell
centred (`up`), so both carry the same relief in km and no more; the fine cells' cut is then averaged over each coarse
cell (`down`), so the two cuts are compared over the same km2. For the network, the fine run's averaged cut is taken
off the coarse surface and read by the coarse world's own readers (`cb8.drain`, `hk.world_flanks`, `read.world`): one
reader, one grid, two erosions.

Must never: move CB-R2's reader or its limit (1.86, Ruling KX); read a river the engine drew; be read as engine code.
Nothing here is engine code.
"""
import json
import os
import sys

import numpy as np
from scipy import ndimage as ndi

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "causal-belts-cb8-erosion-2026-12-20"))
import cb8  # noqa: E402  (puts every earlier folder on the path)

hk, read = cb8.hk, cb8.read
from fast import p2  # noqa: E402

CELLS = (1.5625, 0.78125, 0.390625)   # the 3 200, 1 600 and 800 km windows' cells (2 048 across)
SYN_KM = (100.0, 200.0)               # `cells.py`'s flank: 100 km from divide to sea, 200 km along it
SYN_SLOPE = 40.0                      # m/km, `cells.py`'s
SYN_NOISE_M = float(os.environ.get("CELLS_NOISE", "30"))   # `cells.py`'s 30 m, seed 20261220; `CELLS_NOISE=0`: a plane
EDGE_KM = 10.0                        # `syn`: outlets and cuts this near the flank's pinned side edges are not read


def up(a, k, order=1):
    """`a` on cells `k` times narrower, cell centred (each fine cell centre sampled from the coarse surface)."""
    return ndi.zoom(a.astype(float), k, order=order, mode="nearest", grid_mode=True)


def down(a, k):
    """The mean of each `k` by `k` block: a fine field averaged over each coarse cell."""
    gh, gw = a.shape[0] // k, a.shape[1] // k
    return a[:gh * k, :gw * k].reshape(gh, k, gw, k).mean((1, 3))


class Flank:
    """The fields `cb8.run_erosion` reads, for the synthetic flank (`cells.py`'s, at any cell size): all of it belt, the
    bottom row of coarse cells the sea, the belt-free ground the noise alone, so `grow` lifts the ramp."""

    def __init__(self, h, sea, base, c):
        self.E = np.full(h.shape, 1000.0)
        self.S3 = np.where(sea, -50.0, h)
        self.c, self.wrap, self.land0, self.L = c, False, np.ones(h.shape, bool), base

    def join(self, L, E):
        return L


def syn_surface(lat):
    """The coarse flank (1.5625 km): `SYN_SLOPE` m/km down to a sea row, `SYN_NOISE_M` of value noise on a lattice of
    `lat` coarse cells, plus 10 m; and its belt-free ground (the noise plus 10 m)."""
    rng = np.random.default_rng(20261220)
    c = CELLS[0]
    ny, nx = int(SYN_KM[0] / c), int(SYN_KM[1] / c)
    noise = ndi.zoom(rng.normal(0, SYN_NOISE_M, (ny // lat + 1, nx // lat + 1)), lat, order=1)[:ny, :nx]
    y = (np.arange(ny)[:, None] + 0.5) * c
    return SYN_SLOPE * (SYN_KM[0] - y) + noise + 10.0, noise + 10.0


def syn_outlets(h, sea, c):
    """The synthetic flank's network, CB-R2's way: drained, D8, each outlet to the sea with the shortest distance its
    catchment comes to the divide (the top edge); transverse where that is at most `REACH` of the 100 km half-width;
    merged within `GAP_KM`, the larger first; Hovius's ratio (`hov.hovius`). Outlets within `EDGE_KM` of the side edges
    are left out. Returns (ratio, transverse outlets kept)."""
    gh, gw = h.shape
    free = ~sea
    free[0, :] = free[:, 0] = free[:, -1] = False
    hd = cb8._drain(h.ravel().astype(float), free.ravel(), gh, gw, cb8.DRAIN_EPS_M).reshape(h.shape)
    rec, _ = p2.d8(hd, sea, False, c * c)
    land = ~sea
    out_cell, ex = hk.hov.exits(land, rec)
    on = ex >= 0
    y = np.repeat((np.arange(gh) + 0.5) * c, gw)
    reach = ndi.minimum(y[on], ex[on], out_cell)
    area = ndi.sum(np.ones(on.sum()), ex[on], out_cell) * c * c
    x = (out_cell % gw + 0.5) * c
    side = (x >= EDGE_KM) & (x <= SYN_KM[1] - EDGE_KM)
    i = np.flatnonzero(side)
    i = i[np.argsort(-area[i])]
    o = np.stack([x[i], (out_cell[i] // gw + 0.5) * c], 1)
    hv, n = hk.hov.hovius(o, np.full(len(i), SYN_KM[0]), x[i], reach[i] <= hk.hov.REACH * SYN_KM[0])
    return hv, n


def syn(*specs):
    """Each erosion on the synthetic flank at the three cell sizes, on a noise lattice of `CELLS_LATTICE` coarse cells
    (default 2, 3.125 km; 4 is 6.25 km). One JSON line per erosion: the cut (p10, p50, p90, mean, metres) of each cell
    size averaged over the coarse cells, away from the pinned edges; the median ratios fine over coarse; and the
    network read at each cell size (`syn_outlets`) and, for the finer two, on their cut averaged onto the coarse cells.
    `across_sd`: the cut's standard deviation across the slope (along each coarse row), mean over the rows, metres: how
    much the cut gathers into channels at each cell size (on a plane, 0 is a sheet cut evenly)."""
    lat = int(os.environ.get("CELLS_LATTICE", "2"))
    coarse, base_c = syn_surface(lat)
    e = int(EDGE_KM / CELLS[0])
    for spec in specs:
        res, cuts = {}, {}
        for c in CELLS:
            k = int(round(CELLS[0] / c))
            h, base = up(coarse, k), up(base_c, k)
            sea = np.zeros(h.shape, bool)
            sea[-k:, :] = True
            after = cb8.run_erosion(Flank(h, sea, base, c), h, spec, bare=h)
            cut = down(h - after, k)
            cuts[c] = cut[e:-1, e:-e]
            q = np.percentile(cuts[c], (10, 50, 90))
            sea_c = np.zeros(coarse.shape, bool)
            sea_c[-1, :] = True
            row = dict(cut=[round(float(v), 1) for v in q], mean=round(float(cuts[c].mean()), 1),
                       across_sd=round(float(cuts[c].std(axis=1).mean()), 1), hovius=syn_outlets(after, sea, c))
            if k > 1:
                row["hovius_on_coarse"] = syn_outlets(np.where(sea_c, coarse, coarse - cut), sea_c, CELLS[0])
            res[str(c)] = row
        p50 = [float(np.median(cuts[c])) for c in CELLS]
        print(json.dumps(dict(erosion=spec, lattice_km=lat * CELLS[0], noise_m=SYN_NOISE_M, **res,
                              p50_ratio=[round(p50[1] / p50[0], 3), round(p50[2] / p50[1], 3)],
                              mean_ratio=[round(float(cuts[CELLS[1]].mean() / cuts[CELLS[0]].mean()), 3),
                                          round(float(cuts[CELLS[2]].mean() / cuts[CELLS[1]].mean()), 3)])), flush=True)


class Fine:
    """A world on cells `k` times narrower, for `cb8.run_erosion`: the envelope, stage 3 and the belt-free ground
    upsampled (`up`), old land by its nearest coarse cell. `join(L, E)` gives the belt-free ground back, which is all
    `cb8.base_of` asks of it (the surface with no envelope)."""

    def __init__(self, w, k):
        self.c, self.wrap = w.c / k, w.wrap
        self.E, self.S3 = up(w.E, k), up(w.S3, k)
        self.land0 = up(w.land0.astype(float), k, order=0) > 0.5
        self.L = up(w.join(w.L, np.zeros_like(w.E)), k)

    def join(self, L, E):
        return L


def twox(stem, surface, *specs):
    """Each erosion on one world's saved surface, on its own cells and on cells half as wide. One JSON line per erosion:
    the cut over the belt both ways (the fine one averaged over each coarse cell; p10, p50, p90, metres) and the median
    ratio; then, for each, CB-R2 on every flank (`hk.world_flanks`: transverse outlets and ratio) and coherence
    (`read.world`), both on the drained surface and on the world's own grid, and the share that drained into pits."""
    w, S, _ = cb8.load(stem, surface)
    bare = np.load(f"{cb8.sd.OUT}/f6_{stem}_none.npz")["S"].astype(float)
    g = hk.geometry(w, w.S3)
    free = cb8.free_mask(w)
    k = 2
    wf = Fine(w, k)
    Sf, bf = up(S, k), up(bare, k)
    both = free & (down(cb8.free_mask(wf).astype(float), k) == 1.0)
    for spec in specs:
        hc = cb8.run_erosion(w, S, spec, bare=bare)
        hf = cb8.run_erosion(wf, Sf, spec, bare=bf)
        dc, df = (S - hc), down(Sf - hf, k)
        out = dict(world=stem.replace("_c0+nf", ""), surface=surface, erosion=spec, cells=int(both.sum()))
        for tag, cut in (("own", dc), ("half", df)):
            h, stuck = cb8.drain(w, S - np.where(free, cut, 0.0))
            r = read.world(w, g, h)
            out[tag] = dict(cut=[round(float(v)) for v in np.percentile(cut[both], (10, 50, 90))], coh=r.get("coh"),
                            hk={a: v[:2] for a, v in hk.world_flanks(w, g, h).items()}, stuck=stuck)
        out["p50_ratio"] = round(float(np.median(df[both]) / np.median(dc[both])), 3)
        out["mean_ratio"] = round(float(df[both].mean() / dc[both].mean()), 3)
        print(json.dumps(out), flush=True)


def tab(*files):
    """`syn` lines: cut p50 at each cell size, the ratios, the network; `twox` lines: per world the ratio, coherence
    both ways, and every flank's CB-R2 both ways, with the flanks over 1.86 on one side only."""
    rows = [json.loads(l) for f in files for l in open(f) if l.startswith("{")]
    syn_rows = [r for r in rows if "lattice_km" in r]
    if syn_rows:
        print("| erosion | lattice km | cut p50 m at 1.5625 / 0.78125 / 0.390625 km | p50 ratio half / coarse (two steps) | mean ratio | Hovius (outlets) at each cell size | on the coarse cells |")
        print("|---|---|---|---|---|---|---|")
        for r in syn_rows:
            p = " / ".join(str(r[str(c)]["cut"][1]) for c in CELLS)
            hv = " / ".join(f"{r[str(c)]['hovius'][0]} ({r[str(c)]['hovius'][1]})" for c in CELLS)
            hc = " / ".join(f"{r[str(c)]['hovius_on_coarse'][0]} ({r[str(c)]['hovius_on_coarse'][1]})" for c in CELLS[1:])
            print(f"| `{r['erosion']}` | {r['lattice_km']} | {p} | {r['p50_ratio'][0]}, {r['p50_ratio'][1]} | {r['mean_ratio'][0]}, {r['mean_ratio'][1]} | {hv} | {hc} |")
        print()
    tw = [r for r in rows if "p50_ratio" in r and "own" in r]
    if tw:
        print("| world | surface | erosion | cut p50 m own / half | p50 ratio | mean ratio | coherence own / half | flanks: CB-R2 own / half (outlets); * over 1.86 |")
        print("|---|---|---|---|---|---|---|---|")
        f = lambda v: "-" if v is None or v[1] is None else f"{v[1]}{'*' if v[1] > 1.86 else ''} ({v[0]})"  # noqa: E731
        for r in tw:
            ks = sorted(set(r["own"]["hk"]) | set(r["half"]["hk"]))
            fl = "; ".join(f"{a} {f(r['own']['hk'].get(a))} / {f(r['half']['hk'].get(a))}" for a in ks
                           if (r["own"]["hk"].get(a) or [0, None])[1] is not None or (r["half"]["hk"].get(a) or [0, None])[1] is not None)
            print(f"| {r['world']} | {r['surface'].replace('new+wide+wob=15+stiff=40', 'folds')} | `{r['erosion']}` | {r['own']['cut'][1]} / {r['half']['cut'][1]} | "
                  f"{r['p50_ratio']} | {r['mean_ratio']} | {r['own']['coh']} / {r['half']['coh']} | {fl} |")


if __name__ == "__main__":
    {"syn": syn, "twox": twox, "tab": tab}[sys.argv[1]](*sys.argv[2:])
