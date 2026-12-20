"""CB-7's study prototype (Ruling LA (r), 2026-12-20): the rock the engine's own foreland column gives (`lith.py`, the
port of `foreland::column_at` and `beds_at`) drives two structural choices and the erosion, on column 4 (round 4's folds,
the thrust sheets `sh=110+in=0.5+long=1+fl=0.35` numbered tip to tip, CB-8's `net+smooth` erosion).

    python cb7.py folds <stem>                    # `verg`: round 4's folds redrawn with a forelimb by the column's
                                                  # detachment; asserts the all-symmetric redraw is the saved surface
    python cb7.py structure <stem>                # forelimb ratio by detachment on round 4, `verg` and the salt mutant
    python cb7.py stage6 <stem> [<surface>]       # CB-C2 (c) and LB-B5 at stage 6 (no erosion), with their mutants
    python cb7.py run <stem> <surface> <arm>...   # build (folds + column 4's sheets), erode, drain, read: one JSON line
    python cb7.py tab <jsonl>...                  # the tables of the README
    python cb7.py rockread <stem> <surface> <erosion>...   # ridges on the member, relief by rock, contacts crossed
    python cb7.py sheet <name> <stem> <y,x> <saved>...   # frames/<name>.jpg: hillshade x1 and x4, and the rock at x4

`<surface>` is `new+wide+wob=15+stiff=40` (round 4, saved in CB5_OUT) or `...+verg` (made by `folds`). An arm is `blind`
(column 4 as committed: the erosion reads no rock) or `rock=<c>` (the stream-power coefficient times
`(kappa / KAPPA_REF) ** c`, the exposed rock re-cut from the rising, eroding surface at every step), optionally
`rock=<c>+prism=1` (the prism's rock on the whole outer forearc, `prism_ground`).

**Vergence (`folds`).** Real belts: fold-and-thrust belts on shale or basement verge toward the foreland (steep, short
forelimbs); belts on salt "generally lack a dominant sense of vergence" and carry "broad, relatively symmetric folds"
(Dahlen 1990, p. 95, after Davis and Engelder 1985; Costa and Vendeville 2002 in analogue models). So a fold whose axis
middle stands on a salt column is drawn symmetric and every other fold with the sheets' forelimb (`FORELIMB` 0.35 of the
width, `belt::FORELIMB_SHARE`, labelled judgement in the engine), down the envelope smoothed over `sheets.FRONT_KM`.
Drawn by `sheets._draw_asym` on each subset and joined by the maximum, which is what `folds._draw` does over all lenses,
so no new kernel.

**The intersect (stage 6, `Strat`).** Per cell on fold ground (zones `folds.FOLDED`, `E` over 10 m, land) and on sheet
ground, the stack of its patch, top down. The stratigraphic depth of the stage-5 ground is `t0 * min(1, ridge /
(RIDGE_SHARE * A))`, `t0` the top weak bed's thickness, `ridge` the fold or sheet height, `A` the local amplitude (its
maximum within `cb8.FOLD_KM`, twice that on sheet ground): the competent member's top is the ground across a fold (a
whaleback is the competent member's carapace, the Valley-and-Ridge and Zagros reading of section 10 and LB-3's rule),
and the top weak bed thickens to its full `t0` in the syncline between; fill (`o8.syncline_fill`) above that depth is
weak sediment. The erosion then cuts down from there: depth = that + (the rising uneroded column - the surface).
Elsewhere the engine's own stage-6 rock today (the harness's `.rock.u8`) with LB-4's rule: a competent cap goes to shale
once the cut passes the column's `competent_km`.

Constants: `RIDGE_SHARE` 0.25 (judgement: a fold's foot, where its lens has a quarter of its height); `KAPPA_REF`
sandstone's 0.8 (judgement: the competent clastic member keeps today's coefficient; a fixed reference, never a per-map
mean, which would change with the window); fill, salt and the detachment take shale's kappa (judgement: the engine has
no evaporite or loose-fill rock in the belt; `Rock::Unconsolidated` is the alternative). Every kappa is
`geology::ROCK_PROPS`' (judgement column, ordering after Stock and Montgomery 1999 and Sklar and Dietrich 2001).

Needs CB5_FIELDS (the harness dumps, for `.seg.u32` and `.rock.u8`) and CB5_OUT (this lane's own scratch). Must never:
write outside CB5_OUT and this folder; move CB-R2's reader or its limit (1.86, Ruling KX); choose a constant per flank or
per world; be read as engine code. Nothing here is engine code.
"""
import json
import os
import sys

import numpy as np
from scipy import ndimage as ndi
from scipy.stats import spearmanr

HERE = os.path.dirname(os.path.abspath(__file__))
EV = os.path.join(HERE, "..")
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(EV, "causal-belts-cb8-cells-2026-12-20"))
import col4  # noqa: E402  (puts pre, sheets, cb8 and every earlier folder on the path)
import lith  # noqa: E402

sheets, cb8 = col4.sheets, col4.cb8
k6, hk, folds, read = sheets.k6, sheets.hk, sheets.folds, sheets.read
from fast import o8, sd  # noqa: E402

FIELDS = os.environ["CB5_FIELDS"]
ROUND4 = "new+wide+wob=15+stiff=40"
SHEETS = "sh=110+in=0.5+long=1+fl=0.35"          # column 4's sheets with the sheets spec's forelimb (S8)
EROSION = sheets.CANDIDATE + "+net=1.5625+smooth=1"   # Ruling LA (l): `net+smooth`
FORELIMB = 0.35        # `belt::FORELIMB_SHARE` (labelled judgement in the engine): the sheets spec's S8 value
SALT_FL = 0.5          # a fold on a salt column: symmetric (Dahlen 1990 p. 95; Davis and Engelder 1985)
RIDGE_SHARE = 0.25     # judgement: the competent member is the ground where the ridge stands at this share of `A` or more
FILL_MIN_M = 1.0       # fill thinner than this is none: the saved surfaces are float32, so `S5 - S3 - ridge` carries
                       # rounding of either sign, and a crest sits exactly on the member's top (measured: without it half
                       # the crests read shale); 1 m is the syncline read's own threshold
KAPPA = np.array([0.30, 0.35, 0.80, 0.40, 0.40, 0.50, 2.0, 0.60, 0.80, 2.5, 4.0, 2.5, 2.5])   # ROCK_PROPS, then FILL, SALT
FILL, SALT_R = 11, 12  # prototype-only codes past `Rock::Unconsolidated` (10): syncline fill and the salt detachment
KAPPA_REF = 0.80       # judgement: sandstone's kappa, so the competent clastic member keeps today's coefficient
WEAK = (lith.SHALE, FILL, SALT_R, lith.UNCONSOLIDATED)
SED = (lith.LIMESTONE, lith.SANDSTONE, lith.SHALE, lith.UNCONSOLIDATED, FILL, SALT_R)
NB = 8                 # stack slots: 5 cover beds, the detachment, the basement, and one spare (always basement)


def world(stem):
    """`folds.stage3`'s world plus the patch number (`.seg.u32`) and the engine's stage-6 rock (`.rock.u8`)."""
    w = folds.stage3(stem)
    js = json.load(open(f"{FIELDS}/{stem}.json"))
    w.seg = np.fromfile(f"{FIELDS}/{stem}.seg.u32", "<u4").reshape(js["gh"], js["gw"])
    w.rock0 = np.fromfile(f"{FIELDS}/{stem}.rock.u8", np.uint8).reshape(js["gh"], js["gw"])
    return w


def stacks(w):
    """Per cell: (bottoms km, shape (gh, gw, NB), ascending, inf past the last; rocks, int8; t0 km; t_comp km; detachment
    code), from `lith.beds_at_ij` per patch. A basement column (`beds_at` empty) gets LB-4's cap over shale: the member
    `competent_km` thick, shale to the cover's base, then gneiss (the engine's rule today, not a new stack)."""
    gh, gw = w.seg.shape
    bot = np.full((gh, gw, NB), np.inf)   # float64: the crest's depth `t0` must equal the bed's bottom exactly
    rk = np.full((gh, gw, NB), lith.GNEISS, np.int8)
    t0, tc, det = np.zeros((gh, gw)), np.zeros((gh, gw)), np.zeros((gh, gw), np.int8)
    for s, (c, (beds, d, dk)) in lith.stacks_for(w.seg, w.seed).items():
        m = w.seg == s
        cap = lith.LIMESTONE if c["carbonate"] else lith.SANDSTONE
        if not beds:   # a basement column: LB-4's cap over shale
            layers = [(cap, c["competent_km"]), (lith.SHALE, max(c["cover_km"] - c["competent_km"], 0.0))]
        else:
            layers = beds + [(SALT_R if d == lith.SALT_DET else lith.SHALE, dk)]
        z = 0.0
        for k, (r, t) in enumerate(layers):
            z += t
            bot[m, k], rk[m, k] = z, r
        rk[m, len(layers)] = lith.GNEISS
        t0[m] = 0.0 if not beds else beds[0][1]
        tc[m] = c["competent_km"]
        det[m] = d
    return bot, rk, t0, tc, det


def grounds(w, ridge, on):
    """(fold ground, all intersect ground, A: the local amplitude in metres)."""
    fz = np.isin(w.zone, folds.FOLDED) & (w.E > cb8.E_TOE_M) & (w.S3 >= 0)
    r = int(round(cb8.FOLD_KM / w.c))
    A = np.where(on, ndi.maximum_filter(ridge, size=4 * r + 1), ndi.maximum_filter(ridge, size=2 * r + 1))
    return fz, fz | on, A


def prism_ground(w):
    """`+prism=1`: the outer half of every bare forearc flank, whatever its width (`sheets.ground` at W0 0 and `in` 0.5, in
    `FOREARC`). Why: the sheets stand only where the flank's half-width is 110 km or more, and on 3 200 km 31337 a gap
    about 27 km wide with straight edges opens where the half-width dips to 98-108 km and the nearest margin cell jumps
    (`rel` -103 to -9 km between neighbours; measured 2026-12-20). Read as a rock contact (prism sediment against the
    engine's forearc granite) that edge became a straight scarp under rock-aware erosion (the x4 frame). Under this
    option the prism's rock covers the outer forearc whatever its width, and the sheets are only its structure."""
    g = hk.geometry(w, w.S3)
    return sheets.ground(w, g, cb8.shares(w, g), {"sh": 0.0, "in": 0.5}) & (w.zone == 7)


def rock_on(w, on, arm):
    """The rock's ground beside the folds for an arm or a saved tag: the sheet ground, with `prism_ground` added when the
    arm carries `prism=1`."""
    return on | prism_ground(w) if "prism=1" in arm else on


def strat0(w, S5, ridge, on, t0):
    """Stratigraphic depth (km) of the stage-5 ground on the intersect ground: `t0 * min(1, ridge / (RIDGE_SHARE * A))`,
    minus the fill above the folded ground (`S5 - S3 - ridge`, metres to km). Negative: in the fill."""
    _, _, A = grounds(w, ridge, on)
    share = np.where(A > 1.0, np.minimum(1.0, ridge / np.maximum(RIDGE_SHARE * A, 1e-9)), 0.0)
    fill = S5 - np.where(w.S3 >= 0, w.S3 + ridge, w.S3)
    fill = np.where(fill > FILL_MIN_M, fill, 0.0) / 1000.0
    return t0 * share - fill


def rock_at(d, bot, rk):
    """The rock at stratigraphic depth `d` (km) per cell of a flat selection: FILL where `d` < 0."""
    idx = (d[:, None] >= bot).sum(1)
    out = rk[np.arange(len(d)), np.minimum(idx, NB - 1)].astype(np.int16)
    return np.where(d < 0, FILL, out)


class Strat:
    """The rock of every belt cell from the column's surface and its cut: `rock(cut_m)` (flat, over `self.idx`)."""

    def __init__(self, w, S5, ridge, on):
        bot, rk, t0, tc, det = stacks(w)
        _, ground, _ = grounds(w, ridge, on)
        self.ground, self.det, self.t0, self.tc = ground, det, t0, tc
        z0 = strat0(w, S5, ridge, on, t0)
        self.z0, self.bot, self.rk = z0[ground], bot[ground], rk[ground]
        self.rock0, self.tcap = w.rock0, tc

    def rock(self, cut_m, sel=None):
        """The exposed rock per cell (full grid) under a cut in metres (full grid). Off the intersect ground: the dumped
        rock, a limestone or sandstone cap turning to shale once the cut passes `competent_km` (LB-4)."""
        out = self.rock0.astype(np.int16).copy()
        capped = np.isin(out, (lith.LIMESTONE, lith.SANDSTONE)) & (cut_m / 1000.0 > self.tcap)
        out[capped] = lith.SHALE
        g = self.ground
        out[g] = rock_at(self.z0 + cut_m[g] / 1000.0, self.bot, self.rk)
        return out


_STRIKE = {}   # `redraw` with `normal`: the folds' own (turned) strike, caught as `k6.wobble` returns it


def front_normal(w, u):
    """The fold's front side as the strike's normal turned toward the envelope's fall: `n = (-ty, tx)` of the strike
    `folds.whalebacks` placed the axes along (caught in `_STRIKE`), flipped where `n . u` < 0, zero where `u` is zero.
    Why: `u` alone is the fall at 10 km and can run well off the fold's normal (the strike is a 40 km structure tensor
    turned by the 15-degree wobble), and `_draw_asym` compresses along whatever direction it is given, so a `u` along the
    axis shortens a nose instead of steepening a limb."""
    tx, ty = _STRIKE["t"]
    nx, ny = -ty, tx
    s = np.sign(nx * u[0] + ny * u[1])
    return nx * s, ny * s


def _fl_draw(flmap, ux, uy):
    """`folds._draw` with each fold drawn by `sheets._draw_asym` at the forelimb share its axis middle's cell gives
    (`flmap`), each share's folds drawn apart and joined by the maximum (what `_draw` does over all lenses). `ux, uy`:
    the front direction per cell, or a callable giving it once the strike is known."""
    def draw(X, Y, T, F, half, high, length, many, knot, low, c, gw, gh, wrap):
        fx, fy = ux() if callable(ux) else (ux, uy)
        mid = {}
        for e in range(len(X)):   # each fold's point nearest its middle along the axis
            f = int(F[e])
            if f not in mid or abs(T[e] - 0.5) < abs(T[mid[f]] - 0.5):
                mid[f] = e
        fl_f = {}
        for f, e in mid.items():
            j = min(max(int(Y[e] / c), 0), gh - 1)
            i = int(X[e] / c) % gw if wrap else min(max(int(X[e] / c), 0), gw - 1)
            fl_f[f] = float(flmap[j, i])
        per = np.array([fl_f[int(f)] for f in F]) if len(F) else np.zeros(0)
        out = np.zeros((gh, gw))
        for fl in np.unique(per):
            k = per == fl
            out = np.maximum(out, sheets._draw_asym(X[k], Y[k], T[k], F[k], half, high, length, many, knot, low, c, gw, gh, wrap, fx, fy, float(fl)))
        return out
    return draw


def redraw(w, flmap, normal=False):
    """Round 4's surface (`k6.build`, committed numbering, as saved) with `_fl_draw` in place of `folds._draw`; the front
    direction `sheets.front_dir` (the sheets spec's S8) or, with `normal`, `front_normal`. Returns (S, fold, the front
    direction drawn with)."""
    g0 = hk.hov.flank.geometry(w, w.S3)
    u = sheets.front_dir(w)
    saved, wob = folds._draw, k6.wobble
    def catch(ww, t, deg):
        _STRIKE["t"] = wob(ww, t, deg)
        return _STRIKE["t"]
    k6.wobble = catch
    used = {}
    def direction():
        used["f"] = front_normal(w, u) if normal else u
        return used["f"]
    folds._draw = _fl_draw(flmap, direction, None)
    try:
        S, fold, _ = k6.build(w, g0, ROUND4)
    finally:
        folds._draw, k6.wobble = saved, wob
    return S, fold, used["f"]


def fl_map(w, salt_fl=None):
    """The forelimb share per cell: `SALT_FL` on a salt column, `FORELIMB` on shale and basement columns."""
    return np.where(w.col // 2 == lith.SALT_DET, SALT_FL if salt_fl is None else salt_fl, FORELIMB)


def cmd_folds(stem):
    """Saves `f6_<stem>_<ROUND4>+verg.npz` (front along `sheets.front_dir`, the sheets spec's S8) and `...+vergn.npz`
    (front along `front_normal`), each with the direction it was drawn with (`fx`, `fy`); first asserts the all-symmetric
    redraw rebuilds the saved round 4 folds (the switch-off identity: every fold at 0.5 through `_draw_asym` is
    `folds._draw` to rounding)."""
    w = world(stem)
    z = np.load(f"{sd.OUT}/f6_{stem}_{ROUND4}.npz")
    f05 = redraw(w, np.full(w.E.shape, 0.5))[1]
    err = float(np.abs(f05 - z["fold"]).max())
    assert err < 1e-2, f"the symmetric redraw is not round 4's folds: {err} m"
    for tag, normal in (("verg", False), ("vergn", True)):
        S, fold, (fx, fy) = redraw(w, fl_map(w), normal)
        np.savez_compressed(f"{sd.OUT}/f6_{stem}_{ROUND4}+{tag}.npz", S=S.astype(np.float32), fold=fold.astype(np.float32),
                            S3=w.S3.astype(np.float32), fx=fx.astype(np.float32), fy=fy.astype(np.float32))
    print(json.dumps(dict(world=stem, identity_max_abs_m=round(err, 5), saved=["verg", "vergn"])), flush=True)


def forelimb(w, field, mask, u):
    """The sheets spec's forelimb bar on a ridge field: cells over 1 m in `mask` with a fall along `u` (unit, per cell);
    the mean of -dh/du where it is negative over the mean of dh/du where it is positive (1: symmetric; 0.65 / 0.35 = 1.86
    for a pure lens read along its own normal)."""
    ux, uy = u
    gy, gx = np.gradient(field, w.c)
    d = (gx * ux + gy * uy)[mask & (field > 1.0) & ((ux != 0) | (uy != 0))]
    neg, pos = -d[d < 0], d[d > 0]
    return round(float(neg.mean() / pos.mean()), 3) if len(neg) > 50 and len(pos) > 50 else None


def cmd_structure(stem):
    """Forelimb ratio per detachment, read along the direction each field was drawn with: round 4's saved folds (along
    `u` and along the strike normal), `verg` (along `u`), `vergn` (along the normal), and the salt mutant of each (every
    fold asymmetric, `SALT_FL` set to `FORELIMB`: the salt reading must leave the symmetric band)."""
    w = world(stem)
    fz = np.isin(w.zone, folds.FOLDED) & (w.E > cb8.E_TOE_M) & (w.S3 >= 0)
    det = w.col // 2
    out = dict(world=stem.replace("_c0+nf", ""))
    u = sheets.front_dir(w)
    vn = np.load(f"{sd.OUT}/f6_{stem}_{ROUND4}+vergn.npz")
    n = (vn["fx"].astype(float), vn["fy"].astype(float))
    r4 = np.load(f"{sd.OUT}/f6_{stem}_{ROUND4}.npz")["fold"].astype(float)
    fields = {"round4_along_u": (r4, u), "round4_along_normal": (r4, n),
              "verg": (np.load(f"{sd.OUT}/f6_{stem}_{ROUND4}+verg.npz")["fold"].astype(float), u),
              "vergn": (vn["fold"].astype(float), n)}
    _, mf, mu = redraw(w, fl_map(w, salt_fl=FORELIMB))
    fields["mutant_salt_asym_verg"] = (mf, mu)
    _, mf, mn = redraw(w, fl_map(w, salt_fl=FORELIMB), True)
    fields["mutant_salt_asym_vergn"] = (mf, mn)
    for k, (f, d) in fields.items():
        out[k] = {name: forelimb(w, f, fz & (det == code), d) for name, code in (("shale", lith.SHALE_DET), ("salt", lith.SALT_DET), ("basement", lith.BASEMENT_DET))}
        out[k]["cells"] = {name: int((fz & (det == code) & (f > 1.0)).sum()) for name, code in (("shale", 0), ("salt", 1), ("basement", 2))}
    ang = np.degrees(np.arccos(np.clip(np.abs(u[0] * n[0] + u[1] * n[1]), 0, 1)))[fz & (r4 > 1.0) & ((u[0] != 0) | (u[1] != 0))]
    out["angle_u_to_normal_deg_p50_p90"] = [round(float(v), 1) for v in np.percentile(ang, (50, 90))]
    print(json.dumps(out), flush=True)


def stage6_read(w, st, ridge, on, rock, S5, h=None):
    """Stage-6 bars on one exposure: CB-C2 (c) (crest cells, ridge at half `A` or more, expose the competent member;
    syncline floors, fill over 1 m, expose weak rock), LB-B5 (fold belt zone land: sedimentary at least 80 %, gneiss and
    schist at most 10 %; core: gneiss and schist at least 50 %)."""
    fz, ground, A = grounds(w, ridge, on)
    crest = ground & (A > 1.0) & (ridge >= 0.5 * A)
    fill = ground & (S5 - np.where(w.S3 >= 0, w.S3 + ridge, w.S3) > 1.0)
    comp = np.isin(rock, (lith.LIMESTONE, lith.SANDSTONE))
    land = (w.E > cb8.E_TOE_M) & (w.S3 >= 0)
    z2, z4 = land & (w.zone == 2), land & (w.zone == 4)
    gs = np.isin(rock, (lith.GNEISS, lith.SCHIST))
    return dict(crest_cells=int(crest.sum()), crest_competent=round(float(comp[crest].mean()), 3) if crest.any() else None,
                crest_on_sheets=round(float(comp[crest & on].mean()), 3) if (crest & on).any() else None,
                syncline_cells=int(fill.sum()), syncline_weak=round(float(np.isin(rock[fill], WEAK).mean()), 3) if fill.any() else None,
                lbb5_foldbelt_sed=round(float(np.isin(rock[z2], SED).mean()), 3) if z2.any() else None,
                lbb5_foldbelt_gneiss_schist=round(float(gs[z2].mean()), 3) if z2.any() else None,
                lbb5_core_gneiss_schist=round(float(gs[z4].mean()), 3) if z4.any() else None)


def cmd_stage6(stem, surface=ROUND4):
    """CB-C2 (c) and LB-B5 at stage 6 on column 4's stage-5 surface (folds + sheets), and two mutants: `RIDGE_SHARE`
    0.25 to 1.0 (only the very crest is the member: CB-C2 (c) must go red) and `t0` dropped (the stack's top at the ground
    everywhere: the synclines' weak beds go and the crests turn shale)."""
    global RIDGE_SHARE
    w = world(stem)
    S5, ridge, on = surface_of(w, stem, surface)
    out = dict(world=stem.replace("_c0+nf", ""), surface=surface)
    st = Strat(w, S5, ridge, on)
    out["design"] = stage6_read(w, st, ridge, on, st.rock(np.zeros(S5.shape)), S5)
    saved = RIDGE_SHARE
    RIDGE_SHARE = 1.0
    try:
        m = Strat(w, S5, ridge, on)
        out["mutant_ridge_share_1"] = stage6_read(w, m, ridge, on, m.rock(np.zeros(S5.shape)), S5)
    finally:
        RIDGE_SHARE = saved
    m = Strat(w, S5, ridge, on)
    m.z0 = np.minimum(m.z0, 0.0)   # the mutant: `t0` dropped, the ground at the stack's top (fill kept)
    out["mutant_t0_dropped"] = stage6_read(w, m, ridge, on, m.rock(np.zeros(S5.shape)), S5)
    print(json.dumps(out), flush=True)


def surface_of(w, stem, surface):
    """(stage-5 surface with column 4's sheets, the ridge field (folds and sheets), sheet ground), built once and saved as
    `f6_<stem>_<surface>+<SHEETS>.npz` (`sheets.build`, numbered tip to tip) with `on` beside it."""
    f = f"{sd.OUT}/f6_{stem}_{surface}+{SHEETS}.npz"
    if os.path.exists(f) and os.path.exists(f + ".on.npy"):
        z = np.load(f)
        return z["S"].astype(float), z["fold"].astype(float), np.load(f + ".on.npy")
    col4.tip_to_tip()
    g = hk.geometry(w, w.S3)
    S, ridge, on, n, _ = sheets.build(w, g, stem, surface, SHEETS, cb8.shares(w, g))
    np.savez_compressed(f, S=S.astype(np.float32), fold=ridge.astype(np.float32), S3=w.S3.astype(np.float32))
    np.save(f + ".on.npy", on)
    return S.astype(np.float32).astype(float), ridge.astype(np.float32).astype(float), on


def erode(w, stem, S5, ridge, on, c):
    """CB-8's `net+smooth` on the stage-5 surface; with `c`, `cb8._incise` reads `(kappa / KAPPA_REF) ** c` of the rock at
    each cell's depth into the column, re-cut every step from the column's uneroded top (it rises with the uplift `keep`
    applies) minus the surface. Returns the drained surface and `stuck`."""
    bare = np.load(f"{sd.OUT}/f6_{stem}_none.npz")["S"].astype(float)
    if c is None:
        return cb8.drain(w, cb8.run_erosion(w, S5, EROSION, bare=bare))
    _, p = cb8.parse(EROSION)
    free = cb8.free_mask(w)
    ys, xs = np.nonzero(free)
    sub = (slice(ys.min() - 1, ys.max() + 2), slice(xs.min() - 1, xs.max() + 2))
    up = np.where(free, np.maximum(bare - cb8.base_of(w, bare), 0.0), 0.0)[sub].ravel()
    top = S5[sub].ravel()
    st = Strat(w, S5, ridge, on)
    shape = S5[sub].shape
    sub_st = _SubStrat(st, sub)
    N, step = int(p["N"]), [0]
    orig = cb8._incise

    def incise(h, order, rec, a, K, m, cc, gw, kp, ac):
        step[0] += 1
        col_top = top - up * (1.0 - step[0] / N)          # the uneroded column: S5 once every step's uplift is in
        r = sub_st.rock((col_top - h).reshape(shape)).ravel()
        return orig(h, order, rec, a, K, m, cc, gw, (KAPPA[r] / KAPPA_REF) ** c, ac)
    cb8._incise = incise
    try:
        h = cb8.run_erosion(w, S5, EROSION, bare=bare)
    finally:
        cb8._incise = orig
    assert step[0] == N, f"the re-cut ran {step[0]} times, not {N}"
    return cb8.drain(w, h)


class _SubStrat:
    """`Strat.rock` on the erosion's sub-window (`cb8.run_erosion` erodes the bounding box of the free cells only). Must
    never be built when an intersect-ground cell lies outside that window: its flat arrays would then misalign (asserted)."""

    def __init__(self, st, sub):
        self.rock0, self.tcap, self.ground = st.rock0[sub], st.tcap[sub], st.ground[sub]
        assert int(st.ground[sub].sum()) == int(st.ground.sum()), "intersect ground outside the erosion's window"
        self.z0, self.bot, self.rk = st.z0, st.bot, st.rk

    rock = Strat.rock


def cmd_run(stem, surface, *arms):
    """One JSON line per arm: `read.world`, the fixed reader's flanks (`hk.world_flanks`), folded shares, cut, `stuck`,
    coherence on sheet ground, B13 against `blind` on the same surface, and the rock reads (stage 6 and after, CB-C2 (d)
    with the rock permuted, the cut by rock, the crests breached)."""
    w = world(stem)
    S5, ridge, on = surface_of(w, stem, surface)
    g = hk.geometry(w, w.S3)
    share = cb8.shares(w, g)
    free = cb8.free_mask(w)
    low = (w.E <= 0) & (w.S3 >= 0)
    for arm in arms:
        c = sheets.parse(arm).get("rock") if arm != "blind" else None
        on_r = rock_on(w, on, arm)
        st = Strat(w, S5, ridge, on_r)
        r6 = st.rock(np.zeros(S5.shape))
        fz, ground, A = grounds(w, ridge, on_r)
        crest = ground & (A > 1.0) & (ridge >= 0.5 * A) & free
        tag = f"{EROSION}" + (f"+{arm}" if c is not None else "")
        f = f"{sd.OUT}/f6_{stem}_{surface}+{SHEETS}@{tag}.npz"
        h, stuck = erode(w, stem, S5, ridge, on_r, c)
        np.savez_compressed(f, S=h.astype(np.float32), fold=ridge.astype(np.float32), S3=w.S3.astype(np.float32))
        blind_f = f"{sd.OUT}/f6_{stem}_{surface}+{SHEETS}@{EROSION}.npz"
        hb = np.load(blind_f)["S"].astype(float) if os.path.exists(blind_f) else None
        cut = S5 - h
        r7 = st.rock(np.maximum(cut, 0.0))
        k6c = KAPPA[r6]
        fzf = fz & free
        rng = np.random.default_rng(20261220)
        rho = lambda a, b: round(float(spearmanr(a, b)[0]), 3)  # noqa: E731
        kz, cz = k6c[fzf], cut[fzf]
        perm = rng.permutation(kz)
        comp6 = np.isin(r6, (lith.LIMESTONE, lith.SANDSTONE))
        rel = lambda x: ndi.maximum_filter(x, 9) - ndi.minimum_filter(x, 9)  # noqa: E731
        out = dict(world=stem.replace("_c0+nf", ""), surface=surface, arm=arm, erosion=tag, **read.world(w, g, h),
                   hk=hk.world_flanks(w, g, h), folded=share, stuck=stuck,
                   cut=[round(float(v)) for v in np.percentile(cut[free], (10, 50, 90))],
                   coh_sheets=sheets.coh_on(w, h, on), sheet_cells=int(on.sum()),
                   b13a=round(float((h >= 0).mean() - (w.S3 >= 0).mean()), 5),
                   b13b=round(float(np.median(h[low]) / np.median(hb[low]) - 1), 4) if hb is not None and low.any() else None,
                   rho_cut=rho(kz, cz), rho_cut_perm=rho(perm, cz),
                   rho_dcut=rho(kz, cz - (S5 - hb)[fzf]) if hb is not None and c is not None else None,
                   cut_p50_competent_weak=[round(float(np.median(cut[fzf & comp6]))) if (fzf & comp6).any() else None,
                                           round(float(np.median(cut[fzf & ~comp6]))) if (fzf & ~comp6).any() else None],
                   relief9_p50_fold_ground=round(float(np.median(rel(h)[fzf]))),
                   crest_kept_competent=round(float(np.isin(r7[crest], (lith.LIMESTONE, lith.SANDSTONE)).mean()), 3) if crest.any() else None,
                   crest_breached=round(float(np.isin(r7[crest], WEAK + (lith.GNEISS,)).mean()), 3) if crest.any() else None,
                   stage7=stage6_read(w, st, ridge, on_r, r7, S5))
        print(json.dumps(out), flush=True)


def cmd_tab(*files):
    """Per world and surface: each arm's flanks (ratio, outlets; * over 1.86 on 6+ outlets, ^ over on 3-5), then the arm
    table: fails, coherence, cut, rock reads."""
    rows = [json.loads(l) for f in files for l in open(f) if l.startswith("{") and '"arm"' in l]
    by = {}
    for r in rows:
        by.setdefault((r["world"], r["surface"]), {})[r["arm"]] = r
    mark = lambda v: ("*" if v[0] >= col4.BIND else "^") if v[1] is not None and v[1] > col4.LIMIT else ""  # noqa: E731
    for (wd, sf), v in sorted(by.items()):
        arms = list(v)
        keys = sorted({k for r in v.values() for k in r["hk"]})
        print(f"\n{wd} {sf.replace(ROUND4, 'round4')}\n| flank | " + " | ".join(arms) + " |\n|---|" + "---|" * len(arms))
        for k in keys:
            kind = "b" if next(iter(v.values()))["folded"].get(k, 0) < 0.5 else "f"
            cells = []
            for a in arms:
                x = v[a]["hk"].get(k)
                cells.append("-" if x is None or x[1] is None else f"{x[1]}{mark(x)} ({x[0]})")
            print(f"| {k}{kind} | " + " | ".join(cells) + " |")
    print("\n| world | surface | arm | fails (6+) bare/folded | coh | coh sheets | cut p10/50/90 | rho cut (perm) | rho dcut | cut competent/weak | relief9 | crest kept / breached | B13a, B13b | stuck |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for (wd, sf), v in sorted(by.items()):
        for a, r in v.items():
            fb = sum(1 for k, x in r["hk"].items() if x[1] is not None and x[1] > col4.LIMIT and x[0] >= col4.BIND and r["folded"].get(k, 0) < 0.5)
            ff = sum(1 for k, x in r["hk"].items() if x[1] is not None and x[1] > col4.LIMIT and x[0] >= col4.BIND and r["folded"].get(k, 0) >= 0.5)
            print(f"| {wd} | {sf.replace(ROUND4, 'round4')} | {a} | {fb}/{ff} | {r.get('coh')} | {r.get('coh_sheets')} | {r['cut']} | {r['rho_cut']} ({r['rho_cut_perm']}) | "
                  f"{r.get('rho_dcut')} | {r['cut_p50_competent_weak']} | {r['relief9_p50_fold_ground']} | {r['crest_kept_competent']} / {r['crest_breached']} | {r['b13a']}, {r['b13b']} | {r['stuck']} |")


def cmd_rockread(stem, surface, *tags):
    """The Valley-and-Ridge reading on saved eroded surfaces (`tags`: the erosion suffix after `@`): on the intersect
    ground, the final exposure (`Strat` under the cut); the competent share of ridge-top cells (the 5 x 5 maximum, standing
    over 1 m above the 5 x 5 minimum) over the competent share of all cells (`lift`: over 1 when ridges sit on the
    competent member, as the Valley and Ridge's ridges sit on resistant sandstone); the median 9 x 9 relief on competent
    and on weak cells; and the share of intersect-ground cells whose cut crosses two bed contacts or more (what a two-layer
    column would miss). Reads only."""
    w = world(stem)
    S5, ridge, on = surface_of(w, stem, surface)
    free = cb8.free_mask(w)
    for tag in tags:
        on_r = rock_on(w, on, tag)
        st = Strat(w, S5, ridge, on_r)
        _, ground, _ = grounds(w, ridge, on_r)
        g = ground & free
        h = np.load(f"{sd.OUT}/f6_{stem}_{surface}+{SHEETS}@{tag}.npz")["S"].astype(float)
        cut = np.maximum(S5 - h, 0.0)
        r = st.rock(cut)
        comp = np.isin(r, (lith.LIMESTONE, lith.SANDSTONE))
        top = (h >= ndi.maximum_filter(h, 5)) & (h > ndi.minimum_filter(h, 5) + 1.0) & g
        rel = ndi.maximum_filter(h, 9) - ndi.minimum_filter(h, 9)
        d0, d1 = st.z0, st.z0 + cut[ground] / 1000.0
        i0, i1 = (d0[:, None] >= st.bot).sum(1), (d1[:, None] >= st.bot).sum(1)
        crossed = (i1 - i0) + ((d0 < 0) & (d1 >= 0)).astype(int)
        out = dict(world=stem.replace("_c0+nf", ""), surface=surface, erosion=tag, ridge_tops=int(top.sum()),
                   competent_all=round(float(comp[g].mean()), 3), competent_ridge_tops=round(float(comp[top].mean()), 3),
                   lift=round(float(comp[top].mean() / max(comp[g].mean(), 1e-9)), 3),
                   relief9_competent_weak=[round(float(np.median(rel[g & comp]))), round(float(np.median(rel[g & ~comp])))],
                   two_contacts_or_more=round(float((crossed[free[ground]] >= 2).mean()), 4))
        print(json.dumps(out), flush=True)


PALETTE = {lith.GRANITE: (205, 120, 120), lith.GNEISS: (110, 110, 110), lith.SCHIST: (120, 150, 125), lith.LIMESTONE: (225, 225, 190),
           lith.SANDSTONE: (225, 175, 105), lith.SHALE: (110, 95, 140), FILL: (160, 150, 120), SALT_R: (240, 240, 255)}


def cmd_sheet(name, stem, at, *saved):
    """Per saved surface (suffix after `f6_<stem>_`): the hillshade at x1 and at the x4 window from `y,x`, and the rock at
    x4 coloured (limestone cream, sandstone tan, shale purple, fill khaki, gneiss grey, schist green, granite red) over the
    hillshade. Opened and looked at before any reading of them is written."""
    from PIL import Image
    import frames
    w = world(stem)
    tag = stem.replace("_c0+nf", "")
    c = w.c
    y, x = (int(v) for v in at.split(","))
    gh, gw = w.E.shape
    near = (y, y + gh // 4, x, x + gw // 4)
    cols = []
    for s in saved:
        z = np.load(f"{sd.OUT}/f6_{stem}_{s}.npz")
        h = np.where(z["S3"] < 0, -50.0, np.maximum(z["S"], 0.5)).astype(float)
        base = s.split("@")[0]
        b = np.load(f"{sd.OUT}/f6_{stem}_{base}.npz")
        S5, ridge = b["S"].astype(float), b["fold"].astype(float)
        on = rock_on(w, np.load(f"{sd.OUT}/f6_{stem}_{base}.npz.on.npy"), s)
        st = Strat(w, S5, ridge, on)
        rk = st.rock(np.maximum(S5 - z["S"].astype(float), 0.0))
        shade = frames.panel(h, c, near)
        rgb = np.asarray(shade, float).copy()
        sub = rk[near[0]:near[1], near[2]:near[3]]
        land = (h >= 0)[near[0]:near[1], near[2]:near[3]] & ((w.E > cb8.E_TOE_M)[near[0]:near[1], near[2]:near[3]])
        for code, colr in PALETTE.items():
            m = land & (sub == code)
            rgb[m] = 0.45 * rgb[m] + 0.55 * np.array(colr, float)
        short = s.replace(ROUND4, "r4").replace(SHEETS, "sh").replace(EROSION, "net+smooth")
        cols.append([frames.tile(frames.panel(h, c, (0, gh, 0, gw)), f"{tag} {short}, x1"),
                     frames.tile(shade, f"{tag} {short}, x4"), frames.tile(rgb, f"{tag} {short}, x4, rock")])
    W = sum(col[0].width + 6 for col in cols)
    H = sum(t.height + 6 for t in cols[0])
    im = Image.new("RGB", (W, H), "white")
    for i, col in enumerate(cols):
        yy = 0
        for t in col:
            im.paste(t, (i * (t.width + 6), yy))
            yy += t.height + 6
    os.makedirs(f"{HERE}/frames", exist_ok=True)
    im.save(f"{HERE}/frames/{name}.jpg", quality=72, optimize=True)
    print(name, "x4 window at", y, x, flush=True)


if __name__ == "__main__":
    dict(folds=cmd_folds, structure=cmd_structure, stage6=cmd_stage6, run=cmd_run, tab=cmd_tab, rockread=cmd_rockread, sheet=cmd_sheet)[sys.argv[1]](*sys.argv[2:])
