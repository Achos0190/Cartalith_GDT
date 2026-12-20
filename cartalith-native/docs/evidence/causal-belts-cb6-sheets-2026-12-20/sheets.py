"""Thrust sheets on wide bare flanks (study section 11.9's O11, option 2: Fable's advice of 2026-12-20, pending the
owner): does a train of imbricate thrust sheets, with sediment-floored wedge-top basins between them, on the outer part
of a bare flank wider than a threshold, bring that flank under CB-R2 (Hovius's half-width over mean outlet spacing, at
most 1.86, Ruling KX) once CB-8's candidate erosion has run over it?

    python sheets.py run <stem> <surface> <arm> [<arm>...]   # one JSON line per arm, on stdout
    python sheets.py tab <jsonl>...                          # bare flanks before (CB-8's candidate) and after; sheet columns
    python sheets.py sheet <name> <stem> <y,x> <arm>...      # frames/<name>.jpg (cb8.py's sheet, written here)
    python sheets.py grounds <world>...                      # the sheet ground per flank at W0 90, 110 and 130 km

`<surface>` is a round 4 surface saved in CB5_OUT (`none`, `new+wide+wob=15+stiff=40[_k]`). An arm names the sheets:
- `off`: no sheets; the surface is rebuilt by the same code path (the switch-off identity: it must equal the saved one);
- `sh=<W0>`: sheets on bare flanks where the half-width is at least W0 km, from W0 km off the divide to the front (the
  flank's width over the real bare width becomes sheets);
- `sh=<W0>+in=<f>`: the same flanks, sheets from `f` of the half-width off the divide (the outer part);
- `+k=<x>`: the sheets' spacing times `x` of the cover's (round 4's row 4 has 2);
- `+long=1`: the sheets' lengths scaled by the same `k` (round 2: a sheet is a fold scaled `k` times in plan);
- `+fl=<share>` (added 2026-12-20 by the early-uplift round, `causal-belts-cb8-pre-2026-12-20/`): each sheet drawn
  asymmetric, its forelimb (the side down the envelope, toward its own front) `share` of the sheet's width and its
  backlimb the rest, crest on the axis and the width unchanged (`_draw_asym`); absent: round 4's symmetric lens;
- `<arm>@<consts>`: extra erosion constants added to CB-8's candidate (`CANDIDATE`), e.g. `off@mfd=1.1`, `off@pre=0.75`;
  every arm is eroded by the candidate, never another erosion.

What a sheet is here. Round 4's whaleback machinery (`folds.whalebacks` with `k6`'s stiff axes and turned strike, the
`wide` constants) at the thrust-sheet spacing of round 4's row 4 (2 x the cover's), placed only on the sheet ground, then
the syncline fill over everything: the fill between the sheets is the wedge-top (piggyback) basin. No new constant but
the threshold and the inner edge: the sheet's spacing, width, height cap, length and strike are round 4's rows.

Must never: read a river; place a sheet on ground where round 4 places a ridge (zones `folds.FOLDED + folds.SHEETS`),
off the belt (`E` at most 10 m), on the sea, or on a folded flank (folded share 0.5 or more, the reader's rule); move
CB-R2's reader or limit; be read as engine code. Nothing here is engine code.
"""
import copy
import json
import math
import os
import sys

import numpy as np
from numba import njit
from scipy import ndimage as ndi

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "causal-belts-cb8-erosion-2026-12-20"))
import cb8  # noqa: E402  (puts every earlier folder on the path)

k6, hk, folds, read = cb8.k6, cb8.hk, cb8.folds, cb8.read
cb6f = k6.cb6f
from fast import o8, p1, sd  # noqa: E402

CANDIDATE = "grow+K=2+D=0.5+keep=1"   # CB-8's best erosion (its README, section 8 item 5)
SHEET_ROLL = 20                       # sheets draw with `folds.draws`' salt 66 + 20 + k, apart from the folds' 66 + k
RIDGES = folds.FOLDED + folds.SHEETS  # where round 4 already places a ridge: no sheet there
STIFF_KM, WOB_DEG = 40.0, 15.0        # round 4's `stiff` and `wob` (its rows 5 and 4), so sheets and folds share a strike
SADDLE_KM = folds.SADDLE_KM   # a chain's saddle half-length, read once for `_draw_asym` (numba takes it as a constant)
FRONT_KM = 10.0   # `fl`: the envelope is smoothed over this (gaussian sigma) before its fall gives each sheet its front
                  # side (judgement: about a sheet's half-width, so a single cell's step does not flip a sheet's vergence)


@njit(cache=True)
def _draw_asym(X, Y, T, F, half, high, length, many, knot, low, c, gw, gh, wrap, ux, uy, fl):
    """`folds._draw` with each sheet asymmetric: across its axis the cos^2 lens runs `2 fl` of the half-width on the
    front side (`ux, uy`: the unit fall of the smoothed envelope at the axis point) and `2 (1 - fl)` on the back side,
    so the crest stays on the axis, the width is unchanged and the forelimb is the steeper (a fault-bend or
    fault-propagation fold's steep, short forelimb over its long backlimb: Suppe 1983; the engine's
    `belt::FORELIMB_SHARE` 0.35 shapes BR-3's folds the same way). At `fl` 0.5 it is `folds._draw` to rounding. Must
    never move a crest, change a sheet's height or change its full width across the axis (front plus back is always the
    symmetric lens's; the back reaches `2 (1 - fl)` of the half-width past the axis, beyond the symmetric footprint)."""
    out = np.zeros((gh, gw))
    kb, kf = 2.0 * (1.0 - fl), 2.0 * fl
    for e in range(len(X)):
        nose = math.sin(math.pi * T[e]) ** 0.7
        f = F[e]
        for q in range(many[f] - 1):
            nose *= 1 - (1 - low[q, f]) * math.exp(-((T[e] * length[f] - knot[q, f]) / SADDLE_KM) ** 2)
        lens = half[f] * math.sqrt(nose)
        hw = max(lens, c)
        i0, j0 = int(X[e] / c), int(Y[e] / c)
        ja = min(max(j0, 0), gh - 1)
        ia = i0 % gw if wrap else min(max(i0, 0), gw - 1)
        fx, fy = ux[ja, ia], uy[ja, ia]
        r = int(hw * max(kb, kf) / c) + 1
        for j in range(max(j0 - r, 0), min(j0 + r + 1, gh)):
            for i in range(i0 - r, i0 + r + 1):
                ii = i % gw if wrap else i
                if ii < 0 or ii >= gw:
                    continue
                dx, dy = (i + 0.5) * c - X[e], (j + 0.5) * c - Y[e]
                s = dx * fx + dy * fy
                k = kf if s > 0 else kb
                d = math.sqrt(max(dx * dx + dy * dy - s * s, 0.0) + (s / k) ** 2)
                if d < hw:
                    v = high[f] * nose * lens / hw * math.cos(math.pi * d / (2 * hw)) ** 2
                    if v > out[j, ii]:
                        out[j, ii] = v
    return out


def front_dir(w):
    """(ux, uy): per cell, the unit vector down the envelope `E` smoothed over `FRONT_KM`, toward the flank's own front on
    either side of a divide; (0, 0) where it has no fall, which draws that sheet symmetric."""
    Es = ndi.gaussian_filter(np.maximum(w.E, 0.0).astype(float), FRONT_KM / w.c, mode="nearest")
    gy, gx = np.gradient(Es)
    n = np.hypot(gx, gy)
    ok = n > 1e-9
    return np.where(ok, -gx / np.where(ok, n, 1), 0.0), np.where(ok, -gy / np.where(ok, n, 1), 0.0)


def parse(arm):
    """{name: value} of a sheet arm; `off` gives {}."""
    return {} if arm == "off" else {p.partition("=")[0]: float(p.partition("=")[2]) for p in arm.split("+")}


def ground(w, g, share, p):
    """Cells where sheets stand: on the flank's own ground (`hk.geometry`), on a bare flank (folded share under 0.5),
    where the flank's half-width is at least `sh` km, at least `sh` km off the divide (or `in` of the half-width), on the
    belt and off the sea, and not on ground round 4 already folds."""
    out = np.zeros(w.E.shape, bool)
    if not p:
        return out
    own = ~np.isnan(g["wfd"])
    key = np.array([f"{m}{'+' if r > 0 else '-'}" for m, r in zip(g["m"], g["rel"])])
    bare = np.isin(key, [k for k, v in share.items() if v < 0.5]) & (g["rel"] != 0)
    wfd = np.where(own, g["wfd"], 0.0)
    inner = p["in"] * wfd if "in" in p else p["sh"]
    on = own & bare & (wfd >= p["sh"]) & (np.abs(g["rel"]) >= inner)
    out[g["cy"][on], g["cx"][on]] = True
    return out & (w.E > cb8.E_TOE_M) & (w.S3 >= 0) & ~np.isin(w.zone, RIDGES)


def sheet_field(w, g, on, k, roll, long=False, fl=None):
    """The sheets in metres: `folds.whalebacks` on a copy of the world whose only sheet ground is `on` (zone 3, so its
    spacing is `k` x the cover's), with round 4's `wide` constants, stiff axes and turned strike. The copy keeps the core
    and the plateau flat (zone 5) and clears the other zones, so the strike is the folds' own. `long`: the lengths (the
    ridge-body draw, its clip, a chain's longest, the shortest kept) are scaled by `k` too, so a sheet is a fold scaled
    `k` times in plan and keeps the fold's aspect (round 2; without it a sheet 2 spacings apart keeps the fold's 20 km
    median length and `o8.FULL_ASPECT` lowers it to about a third). `fl`: each sheet asymmetric, its forelimb that share of
    its width (`_draw_asym`); None draws round 4's symmetric lens through `folds._draw` itself."""
    if not on.any():
        return np.zeros(w.E.shape), 0, None
    u = copy.copy(w)
    u.zone = np.where(on, 3, np.where(np.isin(w.zone, (4, 5)), 5, 0)).astype(w.zone.dtype)
    u.tc = w.tc * cb6f.WIDE_K
    saved = (o8.HALF_WIDTH, p1.FOLD_RELIEF_PER_KM, folds._place, folds.strike, o8.LEN_MED_KM, o8.LEN_KM, folds.CHAIN_KM, folds.MIN_KM)
    draw = folds._draw
    if fl is not None:
        ux, uy = front_dir(w)
        folds._draw = lambda *a: _draw_asym(*a, ux, uy, float(fl))
    o8.HALF_WIDTH, p1.FOLD_RELIEF_PER_KM = cb6f.WIDE_HALF, p1.FOLD_RELIEF_PER_KM / cb6f.WIDE_K
    if long:
        o8.LEN_MED_KM, o8.LEN_KM = o8.LEN_MED_KM * k, (o8.LEN_KM[0] * k, o8.LEN_KM[1] * k)
        folds.CHAIN_KM, folds.MIN_KM = folds.CHAIN_KM * k, folds.MIN_KM * k
    folds._place = lambda *a: k6._place2(*a, STIFF_KM, 0.0)
    folds.strike = lambda ww, gg, front: k6.wobble(ww, saved[3](ww, gg, front), WOB_DEG)
    try:
        kw = folds.arm_of("new")
        kw.pop("roll")
        kw["sheets"] = k
        fold, got, room, _ = folds.whalebacks(u, g, strike_on=kw.pop("strike", 0), roll=SHEET_ROLL + roll, **kw)
    finally:
        o8.HALF_WIDTH, p1.FOLD_RELIEF_PER_KM, folds._place, folds.strike, o8.LEN_MED_KM, o8.LEN_KM, folds.CHAIN_KM, folds.MIN_KM = saved
        folds._draw = draw
    return np.where(on, fold, 0.0), len(got), room


def build(w, g, stem, surface, arm, share):
    """(stage-5 surface with the sheets, fold + sheet metres, sheet ground, sheets placed, room). The surface is round 4's
    own recipe (`cb6f.build`): S3 plus the ridges, then `o8.syncline_fill`, so `off` must give the saved surface back."""
    p = parse(arm)
    z = np.load(f"{sd.OUT}/f6_{stem}_{surface}.npz")
    fold = z["fold"].astype(float)
    on = ground(w, g, share, p)
    roll = int(surface.partition("_")[2] or 0)
    sh, n, room = sheet_field(w, g, on, p.get("k", folds.SHEET_K), roll, p.get("long", 0) > 0, p.get("fl"))
    ridge = np.maximum(fold, sh)
    S = np.where(w.S3 >= 0, w.S3 + ridge, w.S3)
    S = o8.syncline_fill(w, S, np.zeros(S.shape, bool))
    if not p:   # the saved fold is float32, so a folded surface comes back within one float32 step (0.49 mm at 4 km)
        err = float(np.abs(S.astype(np.float32) - z["S"]).max())
        assert err <= float(np.spacing(np.float32(np.abs(z["S"]).max()))), f"`off` does not rebuild the saved surface: {err} m"
    return S, ridge, on, n, room


def coh_on(w, h, on):
    """Coherence (`read.ridge_sizes`) on the sheet ground instead of the fold ground, None where it has no cells."""
    k = max(1, round(read.CELL_KM / w.c))
    if on.sum() < 50:
        return None
    hc = read.coarse(np.where(w.S3 < 0, -50.0, np.maximum(h, 0.5)), k, False)
    read.on_fold_ground(read.coarse(on.astype(float), k, False) > 0.5)
    try:
        return read.ridge_sizes(hc)["coh"]
    except Exception as e:   # a mask with no ridge body: say so, never a plausible number
        return f"none: {type(e).__name__}"


def run(stem, surface, *arms):
    """Each arm: build, erode by the candidate, drain, read; saves `<surface>+<arm>` and `<surface>+<arm>@<erosion>`."""
    w, _, _ = cb8.load(stem, surface)
    bare = np.load(f"{sd.OUT}/f6_{stem}_none.npz")["S"].astype(float)
    g = hk.geometry(w, w.S3)
    share = cb8.shares(w, g)
    free = cb8.free_mask(w)
    ref_f = f"{sd.OUT}/f6_{stem}_{surface}@{CANDIDATE}.npz"
    ref = np.load(ref_f)["S"].astype(float) if os.path.exists(ref_f) else None
    low = (w.E <= 0) & (w.S3 >= 0)
    for spec in arms:
        arm, _, ero = spec.partition("@")
        ero = CANDIDATE + (f"+{ero}" if ero else "")
        S, ridge, on, n, room = build(w, g, stem, surface, arm, share)
        np.savez_compressed(f"{sd.OUT}/f6_{stem}_{surface}+{arm}.npz", S=S.astype(np.float32), fold=ridge.astype(np.float32), S3=w.S3.astype(np.float32))
        if not on.any() and ref is not None and ero == CANDIDATE:   # no sheet ground: the surface is the saved one (`off`'s
            h, stuck = ref, "re-read"                               # identity), so its saved erosion is re-read, not re-run
        else:
            h, stuck = cb8.drain(w, cb8.run_erosion(w, S, ero, bare=bare))
        np.savez_compressed(f"{sd.OUT}/f6_{stem}_{surface}+{arm}@{ero}.npz", S=h.astype(np.float32), fold=ridge.astype(np.float32), S3=w.S3.astype(np.float32))
        cut = (S - h)[free]
        out = dict(world=stem.replace("_c0+nf", ""), surface=surface, erosion=f"{arm}@{ero}", sheets=arm, **read.world(w, g, h),
                   hk=hk.world_flanks(w, g, h), folded=share,
                   cut=[round(float(v)) for v in np.percentile(cut, (10, 50, 90))],
                   p95_kept=round(float(np.percentile(h[free], 95) / max(np.percentile(S[free], 95), 1e-6)), 3), stuck=stuck,
                   sheet_cells=int(on.sum()), sheets_placed=n, sheet_room=room,
                   sheet_m=[round(float(v)) for v in np.percentile(ridge[on], (50, 90))] if on.any() else None,
                   coh_sheets=coh_on(w, h, on),
                   b13a=round(float((h >= 0).mean() - (w.S3 >= 0).mean()), 5),
                   b13b=round(float(np.median(h[low]) / np.median(ref[low]) - 1), 4) if ref is not None and low.any() else None)
        print(json.dumps(out), flush=True)


def tab(*files):
    """Per line: every bare flank's CB-R2 before (CB-8's candidate, read from its results) and after the sheets, with the
    count over 1.86; then the sheet ground, sheets placed, their height, coherence on them, B13a and B13b."""
    d8 = os.path.join(HERE, "..", "causal-belts-cb8-erosion-2026-12-20", "results")
    before = {(r["world"], r["surface"]): r["hk"] for f in ("r2.jsonl", "heldout.jsonl") for r in map(json.loads, open(f"{d8}/{f}"))
              if r["erosion"] == CANDIDATE}
    rows = [json.loads(l) for f in files for l in open(f) if l.startswith("{")]
    fmt = lambda v: "-" if v is None or v[1] is None else f"{v[1]}{'*' if v[1] > 1.86 else ''} ({v[0]})"  # noqa: E731
    print("| world | surface | arm | bare flank: candidate -> sheets (transverse outlets), * over 1.86 | folded flanks over 1.86 after |")
    print("|---|---|---|---|---|")
    over = [0, 0, 0, 0]
    for r in sorted(rows, key=lambda r: (r["world"], r["surface"], r["erosion"])):
        b = before.get((r["world"], r["surface"]), {})
        bare = sorted(k for k, v in r["folded"].items() if v < 0.5 and (k in r["hk"] or k in b))
        cells = []
        for k in bare:
            v0, v1 = b.get(k), r["hk"].get(k)
            if (v0 and v0[1] is not None) or (v1 and v1[1] is not None):
                cells.append(f"{k} {fmt(v0)} -> {fmt(v1)}")
                over[0] += bool(v0 and v0[1] is not None and v0[1] > 1.86)
                over[1] += bool(v0 and v0[1] is not None)
                over[2] += bool(v1 and v1[1] is not None and v1[1] > 1.86)
                over[3] += bool(v1 and v1[1] is not None)
        fo = [f"{k} {fmt(v)}" for k, v in sorted(r["hk"].items()) if r["folded"].get(k, 0) >= 0.5 and v[1] is not None and v[1] > 1.86]
        print(f"| {r['world']} | {r['surface']} | {r['sheets']} | {'; '.join(cells) or '-'} | {', '.join(fo) or 'none'} |")
    print(f"\nBare flanks over 1.86 / read: candidate {over[0]} / {over[1]}, with the sheets {over[2]} / {over[3]} (pairs above, each counted once per line).")
    print()
    print("| world | surface | arm | sheet cells | sheets | sheet m p50 / p90 | coherence on sheets | B13a | B13b |")
    print("|---|---|---|---|---|---|---|---|---|")
    for f in files:
        for r in (json.loads(l) for l in open(f) if l.startswith("{")):
            print(f"| {r['world']} | {r['surface']} | {r['erosion']} | {r['sheet_cells']} | {r['sheets_placed']} | {r['sheet_m']} | "
                  f"{r['coh_sheets']} | {r['b13a']} | {r['b13b']} |")


def grounds(*worlds):
    """Per world: its bare flanks, their median half-width, and the sheet ground (cells per flank) at W0 90, 110 and 130 km,
    `in` 0.5: which runs the threshold sweep needs. One JSON line per world."""
    for wd in worlds:
        stem = wd + "_c0+nf"
        w = folds.stage3(stem)
        g = hk.geometry(w, w.S3)
        share = cb8.shares(w, g)
        key = np.array([f"{m}{'+' if r > 0 else '-'}" for m, r in zip(g["m"], g["rel"])])
        res = {}
        for w0 in (90, 110, 130):
            on = ground(w, g, share, parse(f"sh={w0}+in=0.5"))[g["cy"], g["cx"]]
            res[w0] = {k: int((on & (key == k)).sum()) for k in np.unique(key) if (on & (key == k)).any()}
        bare = {k: v for k, v in share.items() if v < 0.5}
        wfd = {k: round(float(np.nanmedian(np.where(key == k, g["wfd"], np.nan)))) for k in bare}
        print(json.dumps(dict(world=wd, bare=bare, wfd_p50=wfd, sheets=res)), flush=True)


def sheet(name, stem, at, *arms):
    """`cb8.sheet`, written to this folder's `frames`."""
    cb8.HERE = HERE
    cb8.sheet(name, stem, at, *arms)


if __name__ == "__main__":
    {"run": run, "tab": tab, "sheet": sheet, "grounds": grounds}[sys.argv[1]](*sys.argv[2:])
