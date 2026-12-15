"""CB-5, stage 3 "fill and drain" (Ruling KQ (a)): the surface, its ablation and its frames' arrays.

Reads the `mrb_belts` harness dumps (README section 8) of arm `c0+nf` and writes one line per arm. Nothing here is
engine code. Every constant below is a labelled judgement unless it names a source; sources are in README section 2.

    python stage3_drain.py <stem>      # needs CB5_FIELDS (dumps) and CB5_OUT (scratch for the .npz arms)

`World` re-does the engine's own join (`belt::join_envelope`) so that one input (`L`, `E`) can change at a time; the
constructor asserts that the untouched join reproduces the dumped `.s3.f32`.
"""
import heapq
import json
import math
import os
import sys

import numpy as np
from scipy import ndimage as ndi

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HERE, "..", d) for d in ("causal-belts-cb5-proto-2026-12-15", "causal-belts-cb5-proto2-2026-12-15")]
import cb5_proto as p1  # noqa: E402  run 1: margins, flood, basins, wander noise, hillshade
import cb5_proto2 as p2  # noqa: E402  run 2: dump loader, plain D8, course helpers

FIELDS, OUT = os.environ["CB5_FIELDS"], os.environ["CB5_OUT"]
BELT_ZONES = (2, 3, 9, 4, 5, 6)  # everything but 0 (no belt) and 1 (foreland basin), as `belt_zone_map` numbers them

# --- `L`'s relief taken out as the belt rises (judgements) ---
RELIEF_KM = 40.0  # low-pass that keeps `L`'s regional height and drops the hills that hold water
FADE_KM = 12.0    # width of the fade at the zone edge, so no seam is drawn there
KEEP = 0.15       # share of `L`'s own relief kept, so the belt's ground is not a ruled surface

# --- The moat as a ramp away from the front ---
AXIS = 0.8                   # the axial low sits on the craton side of the basin, as the Ganges does (judgement)
FAN_M_KM, FAN_KM = 1.5, 25.0  # gravel fan: 1-2 m/km over 10-40 km (Dingle et al. 2020)
PLAIN_M_KM = 0.5             # beyond it: the Kosi megafan runs 0.8 to 0.06 m/km from apex to toe
AXIAL_M_KM = 0.2             # along the axis: the middle Po's bed is 0.11-0.28 m/km
LOWLAND_M_KM = 0.02          # outside the zones: a token fall, so the fill adds no hill of its own there (judgement)
OWN_SHARE = 0.5              # "own basins" arm: a basin is the belt's to fill when half of it lies in the zones (judgement)


def smooth(x):
    """Smoothstep on 0..1."""
    x = np.clip(x, 0, 1)
    return x * x * (3 - 2 * x)


def ramp(u, width):
    """Moat depth in metres at `u` km from the front of a basin `width` km wide: fan, plain, then up to the craton."""
    d = lambda x: FAN_M_KM * np.minimum(x, FAN_KM) + PLAIN_M_KM * np.maximum(x - FAN_KM, 0)  # noqa: E731
    v = u / np.maximum(width, 1e-9)
    return -np.where(v <= AXIS, d(u), d(AXIS * width) * (1 - smooth((v - AXIS) / (1 - AXIS))))


def graded_fill(S, sea, wrap, c, grade, noise):
    """Alluvial fill: a priority flood in which each raised cell stands at least `grade` (m/km) x step above the cell
    that drains it, so plain D8 finds no pit and no flat. `noise` (0..1) varies the grade by 0.4-1.6 so that the filled
    plain drains along wandering lines. It only raises ground, never cuts it."""
    gh, gw = S.shape
    s = S.ravel().tolist()
    g = (grade * (0.4 + 1.2 * noise)).ravel().tolist()
    done = bytearray(sea.ravel().astype(np.uint8).tobytes())
    edge = np.zeros_like(sea)
    edge[0, :] = edge[-1, :] = True
    if not wrap:
        edge[:, 0] = edge[:, -1] = True
    near = ndi.binary_dilation(sea, np.ones((3, 3), bool))
    heap = []
    for i in np.flatnonzero(((near | edge) & ~sea).ravel()).tolist():
        done[i] = 1
        heap.append((s[i], i))
    heapq.heapify(heap)
    steps = [(dy, dx, c * math.hypot(dy, dx)) for dy in (-1, 0, 1) for dx in (-1, 0, 1) if dy or dx]
    while heap:
        f, i = heapq.heappop(heap)
        y, x = divmod(i, gw)
        for dy, dx, km in steps:
            yy, xx = y + dy, x + dx
            if wrap:
                xx %= gw
            if not (0 <= yy < gh and 0 <= xx < gw):
                continue
            j = yy * gw + xx
            if done[j]:
                continue
            done[j] = 1
            s[j] = max(s[j], f + g[j] * km)
            heapq.heappush(heap, (s[j], j))
    return np.array(s).reshape(gh, gw)


class World:
    """One dumped world: `S3`, `L`, `E` in metres above the sea, the zones, and the engine's join."""

    def __init__(self, stem):
        self.d, self.stem = FIELDS, stem
        self.js, self.S3, self.L, self.E, self.zone, self.tc, self.col = p2.load(FIELDS, stem)
        ln = json.load(open(f"{FIELDS}/{stem}.lines.json"))
        self.c, self.wrap = self.js["frame"][2], bool(self.js["wrap"])
        self.seed = int(stem.split("_s")[1].split("_")[0])
        self.c0m = (ln["env_sea"] - ln["sea"]) * ln["mpu"]
        self.k = (1 - ln["env_sea"]) / (1 - ln["sea"])
        self.land0 = self.L >= self.c0m - 1e-3
        gh, gw = self.L.shape
        self.noise = p1.wander_noise(gw, gh, self.js["frame"], self.seed ^ 0x51)
        err = float(np.abs(self.join(self.L, self.E) - self.S3).max())
        assert err < 0.01, f"the join does not reproduce the engine's S3: {err} m"
        self.zones = (self.zone != 0) & self.land0

    def join(self, L, E):
        """`belt::join_envelope` on old land. Old sea keeps the dumped value: this lane changes nothing there."""
        g = L - self.c0m
        return np.where(self.land0, self.c0m + np.maximum(g + E * self.k, 0.25 * g), self.S3)

    def stage3(self, relief=False, moat="asis", fill=False, own=False):
        """Stage 3 with any of the three changes: `L`'s relief out, the moat as "ramp" or "none", the graded fill.
        `own` fills only the basins that lie mostly in the zones (a belt can seal a whole continent's interior)."""
        L, E, z, c = self.L, self.E, self.zone, self.c
        if relief:
            mode = ("nearest", "wrap") if self.wrap else "nearest"
            b = ndi.gaussian_filter(self.zones.astype(float), FADE_KM / c, mode=mode)
            low = p1.land_lowpass(L, self.land0, RELIEF_KM / c, self.wrap)
            L = L + (low - L) * smooth((b - 0.5) / 0.5) * (1 - KEEP)
        if moat == "ramp":
            di = ndi.distance_transform_edt(~np.isin(z, BELT_ZONES)) * c
            do = ndi.distance_transform_edt(z != 0) * c
            E = np.where(z == 1, ramp(di, di + do), E)
        elif moat == "none":
            E = np.where(z == 1, np.maximum(E, 0), E)
        S = self.join(L, E)
        self.filled = np.zeros(S.shape, bool)
        if fill:
            grade = np.where(z == 0, LOWLAND_M_KM, AXIAL_M_KM + (FAN_M_KM - AXIAL_M_KM) * smooth(np.maximum(E, 0) / 200.0))
            F = graded_fill(S, S < 0, self.wrap, c, grade, self.noise)
            # only the basins that touch a belt zone are filled; the rest of the world keeps its own lakes
            lab, n = ndi.label(F > S + 1e-6, structure=np.ones((3, 3)))
            inside = np.bincount(lab[z != 0], minlength=n + 1)
            keep = inside > (OWN_SHARE * np.bincount(lab.ravel(), minlength=n + 1) if own else 0)
            keep[0] = False
            self.filled = keep[lab]
            S = np.where(self.filled, F, S)
        return S

    def basins(self, S):
        """CB-R4's count: closed basins over 25 km2 that touch the belt, and their area in km2."""
        fill, _, _ = p1.flood(S, S < 0, self.wrap, self.c ** 2)
        return p1.basins(S, fill, self.zone, self.c ** 2)


ARMS = {  # each source of basins alone, then together
    "moat removed": dict(moat="none"),
    "moat ramp": dict(moat="ramp"),
    "L relief out": dict(relief=True),
    "L relief out + ramp": dict(relief=True, moat="ramp"),
    "fill": dict(fill=True),
    "fill own basins": dict(fill=True, own=True),
    "all three": dict(relief=True, moat="ramp", fill=True, own=True),
}


def main(stem):
    """Prints the ablation table's rows and saves the arms `trunks.py` reads."""
    w = World(stem)
    print(f"{stem}: S3 basins {w.basins(w.S3)[0]}; L alone {w.basins(w.L)[0]}; "
          f"E alone {w.basins(np.where(w.land0, w.E - w.E.min() + 1, -1))[0]}", flush=True)
    saved = {"s3": w.S3}
    away = w.land0 & ~w.zones
    for name, kw in ARMS.items():
        S = w.stage3(**kw)
        dz = S - w.S3
        rms = lambda m: float(np.sqrt((dz[m] ** 2).mean()))  # noqa: E731
        line = f"  {name}: basins {w.basins(S)[0]}; rms change {rms(w.zones):.0f} m in zones, {rms(away):.1f} m outside"
        if kw.get("fill"):
            line += f"; filled {100 * w.filled[w.zones].mean():.1f} % of zones, {(w.filled & ~w.zones).sum() * w.c ** 2:.0f} km2 outside"
            saved[name] = S
        print(line, flush=True)
    np.savez_compressed(f"{OUT}/st3_{stem}.npz", **{k.replace(" ", "_"): v.astype(np.float32) for k, v in saved.items()})


if __name__ == "__main__":
    main(sys.argv[1])
