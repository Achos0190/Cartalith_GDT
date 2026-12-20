"""CB-7's spec review (2026-12-20): the study's prototype (`cb7.py`) at the owner's chosen settings, and the fixes for
the four faults Fable named (Ruling LA (ab)), each behind its own option so it can be read alone.

    python cb7r.py fold <stem>                       # round 4's folds rebuilt with the spacing coupled to the member
    python cb7r.py run <stem> <arm>                  # build, erode (CB-8 `net+smooth`), drain, read: JSON lines
    python cb7r.py frame <name> <stem> <y,x> <out>:<arm>...   # frames/<name>.jpg: x1, x4, x4 rock per column
    python cb7r.py noise                             # the trench noise's 57th percentile (`ACCRETE_AT`), measured
    python cb7r.py read <stem> <arm>                 # `reads` alone on a saved surface (the static bars)
    python cb7r.py crop <name> <stem> <y0,y1,x0,x1> <out>:<arm>...   # frames/<name>.jpg: hillshade crops, member tinted
    python cb7r.py mutant <name> <old> <new> <cmd> <args>...         # a named literal mutant of this file, run once
**The review's arm** (README section 12): `rock=1+prism=1+sed=1+warp=40+iso=1+frac=0.5+sub=1+strip=-1.0`.

**Chosen settings** (Ruling LA (w), (z), (aa)): `c` = 1 (`rock=1`); LB-1's competent member 1.3 times its draw
(`COMP_SCALE`, read by `lith.py`); the spacing coupled to it (`SPACE_SCALE`, default `COMP_SCALE`): `w.tc`, the member
every spacing reads, is scaled before round 4's folds and the sheets are drawn, so both widen 1.3 times and the amplitude
cap `FOLD_RELIEF_PER_KM x cover` rises with them, as the Rust's `cover_at` does when `foreland::COMPETENT_KM` moves;
`cb8.FOLD_KM`, the window a fold's amplitude is read in, widens with the spacing.

**Options** (each `+name=value` in an arm, read by `opts`):
- `sed=1` (Ruling LA (v), Clift and Vannucchi 2004): each subduction margin cell draws a trench-sediment thickness
  `T` from value noise in planet km (`trench_km`); a forearc cell takes the prism (the sheets' ground and the column's
  stack, G-R6) only on the outer `PRISM_SHARE x r` of its flank, `r` growing from 0 at `T` = 1 km to 1 at `T_FULL_KM`,
  so an erosive margin keeps a bare crystalline forearc and the prism tapers out along strike instead of stopping at a
  line. Needs CB5_OUT built with it (the sheets move): `CB7R_SED=1` in the environment of `fold`'s and `run`'s calls.
- `warp=<km>`: the rock reads its patch (`lith.segment_at`) and its latitude at a point displaced by two octaves of
  value noise in planet km, so patch edges and the carbonate line are not ruler-straight (fault 3).
- `iso=1`: isograds. The collision core's gneiss reaches `GNEISS_HALF_KM x (0.5 + n)` from the margin instead of 20 km,
  and every belt's crystalline core (zone 4) grades into its folded cover through a band of schist `ISO_KM x 2 n'`
  wide (0-30 km), the cover metamorphosed (faults 1 and 3).
- `lim=<km>`: on the intersect ground, the rock is read under the cut smoothed over this many km (gaussian, normalised
  on the ground) instead of each cell's own cut (fault 2). **Tried and dropped**: it raised the speckle (README 12.2).
- `sub=1` (fault 2): a cell takes the competent member when the member's slot overlaps the depths half-way to its 8
  neighbours (`sub_cell`), not only when the cell's centre depth lies in it: a member thinner than a cell's depth span
  on a limb is otherwise sampled as dots (the speckle).
- `strip=<X>` (fault 2): the structural level (`level`): `t0 x X` added to every intersect-ground depth when X > 0, or
  `t0 x |X| x n` with value noise `n` on `LEVEL_LATTICE_KM` when X < 0 (the review's arm: -1.0, culminations and
  depressions along strike); the member then crops out round plunging noses and in synclines where the level is high.
- `isokm=<km>`: `ISO_KM` for one arm (the band-width sweep). `grade=1`: the isograd band's schist erodes in
  `GRADE_STEPS` steps from schist's kappa at the core to shale's at the band's edge. **Tried and not kept** (12.2).
- `frac=<F>`: crystalline rock (granite, gneiss) in the active belt (zones 3, 4, 7, 9) erodes as fractured rock,
  `kappa_eff = KAPPA_REF^F kappa^(1-F)` (Zondervan et al.'s fractures narrowing the landscape's range by up to half;
  Molnar, Anderson and Anderson 2007) (faults 1 and 4).

Needs CB5_FIELDS, CB5_OUT (this lane's own scratch). Nothing here is engine code. Must never: write outside CB5_OUT
and this folder; choose a constant per world or per flank; read a river.
"""
import json
import os
import sys

os.environ.setdefault("COMP_SCALE", "1.3")
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import cb7  # noqa: E402

np, ndi, lith, folds, k6, hk, sheets, cb8, sd = cb7.np, cb7.ndi, cb7.lith, cb7.folds, cb7.k6, cb7.hk, cb7.sheets, cb7.cb8, cb7.sd
from scipy.spatial import cKDTree  # noqa: E402

SPACE = float(os.environ.get("SPACE_SCALE", os.environ["COMP_SCALE"]))
ROUND4, SHEETS, EROSION = cb7.ROUND4, cb7.SHEETS, cb7.EROSION
OPTS = {}

# --- trench sediment (option `sed`, Ruling LA (v)) ---
TRENCH_LATTICE_KM = 500.0   # judgement: real margins change between accretion and erosion over a few hundred km
                            # (Clift and Vannucchi 2004's Table 1 segments)
TRENCH_SALT = 0x7E5C1D07
ACCRETE_SHARE = 0.43        # Clift and Vannucchi 2004: 57 % of active margins are erosive
ACCRETE_AT = None           # the noise's (1 - ACCRETE_SHARE) quantile: `noise` measures it; set below
T_MIN_KM, T_ACC_KM, T_MAX_KM = 0.3, 1.0, 8.0   # North Chile 0.3 km; accretion over about 1 km; Makran's 6-7.5 km
                                               # rounded up (Clift and Vannucchi 2004, paragraphs 34, 53, Table 1)
T_FULL_KM = 3.0             # judgement: the prism takes its full share of the flank at 3 km of trench fill (the
                            # wedges' 45-200 km widths on 1.2-8 km of sediment, Clift and Vannucchi 2004 Table 2)
PRISM_SHARE = 0.5           # the outer half of the flank (G-R6's `in` 0.5, the sheets' own)
# --- contacts (option `warp`) ---
WARP = ((120.0, 1.0, 0x5A3C0001), (30.0, 0.25, 0x5A3C0003))   # (lattice km, share of the amplitude, salt): two octaves
# --- isograds (option `iso`) ---
ISO_KM = 15.0               # judgement: the mean width of the schist between a crystalline core and its cover
ISO_LATTICE_KM = 80.0       # judgement: isograds bow over a few tens of km (domes, culminations)
ISO_SALT, GNEISS_SALT = 0x150C0A01, 0x150C0A02
GNEISS_HALF_KM = 20.0       # `geology::GNEISS_HALF_KM`
# --- prototype rock codes past cb7's (FILL 11, SALT_R 12) ---
FGRANITE, FGNEISS = 13, 14
GSCHIST0, GRADE_STEPS = 15, 4   # option `grade`: the isograd band's schist in 4 steps from the core (codes 15-18)
KAPPA0 = cb7.KAPPA.copy()


def opts(arm):
    """{name: value} of an arm (`blind` gives {})."""
    return {} if arm == "blind" else sheets.parse(arm)


# ---------------------------------------------------------------- noise in planet km (`cartalith_noise`, ported)
def hash_np(x, y, s):
    """`cartalith_noise::hash` on int arrays: `(x*374761393 + y*668265263 + s*362437)` in doubles, ToUint32, xor-shift 13,
    as i32 times 1274126177, ToUint32, xor-shift 16, over 2^32 - 1 (`lith.hash2`, vectorised; asserted equal in `noise`)."""
    h0 = np.asarray(x, np.float64) * 374761393.0 + np.asarray(y, np.float64) * 668265263.0 + float(s) * 362437.0
    h1 = np.trunc(h0).astype(np.int64) & 0xFFFFFFFF
    h2 = h1 ^ (h1 >> 13)
    h2s = np.where(h2 >= 2 ** 31, h2 - 2 ** 32, h2).astype(np.float64)
    h4 = np.trunc(h2s * 1274126177.0).astype(np.int64) & 0xFFFFFFFF
    h5 = h4 ^ (h4 >> 16)
    return h5 / 4294967295.0


def vnoise(x, y, s):
    """`cartalith_noise::vnoise`: bilinear value noise over `hash`'s lattice with the 3t^2 - 2t^3 smoothstep, 0..1."""
    xi, yi = np.floor(x), np.floor(y)
    u, v = x - xi, y - yi
    u, v = u * u * (3 - 2 * u), v * v * (3 - 2 * v)
    xi, yi = xi.astype(np.int64), yi.astype(np.int64)
    a, b = hash_np(xi, yi, s), hash_np(xi + 1, yi, s)
    c, d = hash_np(xi, yi + 1, s), hash_np(xi + 1, yi + 1, s)
    return a * (1 - u) * (1 - v) + b * u * (1 - v) + c * (1 - u) * v + d * u * v


def planet_km(w):
    """(X, Y) planet km of every cell's centre (`PlanetFrame::km`)."""
    x0, y0, c = w.js["frame"]
    gh, gw = w.E.shape
    return x0 + (np.arange(gw)[None, :] + 0.5) * c + 0.0 * np.arange(gh)[:, None], y0 + (np.arange(gh)[:, None] + 0.5) * c + 0.0 * np.arange(gw)[None, :]


def noise_at(X, Y, lattice_km, salt, seed):
    """`vnoise(X / lattice, Y / lattice, seed ^ salt)`, the seed wrapped to i32 as the engine's `seed ^ SALT`."""
    return vnoise(X / lattice_km, Y / lattice_km, lith._i32(seed ^ salt))


def warp_of(w, X, Y, amp_km):
    """The contact warp in km: two octaves (`WARP`) of `2 vnoise - 1` per axis (salts `s` and `s + 1`), times `amp_km`."""
    wx, wy = np.zeros_like(X), np.zeros_like(Y)
    for lat, share, salt in WARP:
        wx += amp_km * share * (2 * noise_at(X, Y, lat, salt, w.seed) - 1)
        wy += amp_km * share * (2 * noise_at(X, Y, lat, salt + 1, w.seed) - 1)
    return wx, wy


def segment_np(X, Y, seed):
    """`lith.segment_at` on arrays (`foreland`'s nearest jittered site of the 3 x 3 lattice cells, x wrapped, ties to the
    first in the engine's order): the patch number per point."""
    nx, ny, cw, ch = lith.lattice()
    s = lith._i32(seed ^ lith.SALT)
    x = np.mod(X, lith.PLANET_KM)
    y = np.clip(Y, 0.0, lith.PLANET_H_KM)
    ci, cj = np.floor(x / cw).astype(np.int64), np.minimum(np.floor(y / ch).astype(np.int64), ny - 1)
    best, bi, bj = np.full(x.shape, np.inf), np.zeros(x.shape, np.int64), np.zeros(x.shape, np.int64)
    for dj in (-1, 0, 1):
        j = cj + dj
        okj = (j >= 0) & (j < ny)
        jj = np.clip(j, 0, ny - 1)
        for di in (-1, 0, 1):
            iu = ci + di
            i = np.mod(iu, nx)
            sx = (i + 0.5 + (hash_np(i, jj, s) - 0.5) * lith.SEGMENT_JITTER) * cw + (iu - i) * cw
            sy = (jj + 0.5 + (hash_np(i, jj, lith._i32(s + 1)) - 0.5) * lith.SEGMENT_JITTER) * ch
            d = (sx - x) ** 2 + (sy - y) ** 2
            take = okj & (d < best)
            best, bi, bj = np.where(take, d, best), np.where(take, i, bi), np.where(take, jj, bj)
    return bj * nx + bi


# ---------------------------------------------------------------- the world with the options' rock
def trench_km(w, X, Y):
    """Trench sediment thickness (km) at margin points: the noise against `ACCRETE_AT`, log-linear from `T_MIN_KM` to
    `T_ACC_KM` below it and from `T_ACC_KM` to `T_MAX_KM` above it."""
    return t_of_n(noise_at(X, Y, TRENCH_LATTICE_KM, TRENCH_SALT, w.seed))


def t_of_n(n):
    """`trench_km`'s map from the noise (0..1) to the thickness (km)."""
    lo = np.exp(np.log(T_MIN_KM) + (np.log(T_ACC_KM) - np.log(T_MIN_KM)) * np.clip(n / ACCRETE_AT, 0, 1))
    hi = np.exp(np.log(T_ACC_KM) + (np.log(T_MAX_KM) - np.log(T_ACC_KM)) * np.clip((n - ACCRETE_AT) / (1 - ACCRETE_AT), 0, 1))
    return np.where(n < ACCRETE_AT, lo, hi)


def prism_r(w):
    """Per cell: `r` in 0..1 of the nearest subduction-margin cell (`.btype.u8` 2): 0 at `T` 1 km or less, 1 at `T_FULL_KM`.
    NaN where the map has no subduction margin."""
    gh, gw = w.E.shape
    bt = np.fromfile(f"{cb7.FIELDS}/{w.stem}.btype.u8", np.uint8).reshape(gh, gw)
    my, mx = np.nonzero(bt == 2)
    if len(mx) == 0:
        return np.full((gh, gw), np.nan), None
    X, Y = planet_km(w)
    T = trench_km(w, X[my, mx], Y[my, mx])
    yy, xx = np.mgrid[0:gh, 0:gw]
    _, q = cKDTree(np.stack([mx, my], 1)).query(np.stack([xx.ravel(), yy.ravel()], 1))
    r = np.clip((T[q] - T_ACC_KM) / (T_FULL_KM - T_ACC_KM), 0, 1).reshape(gh, gw)
    return r, T


_ORIG_GROUND = sheets.ground


def ground_sed(w, g, share, p):
    """`sheets.ground` with Ruling LA (v): on the forearc (zone 7) only the outer `PRISM_SHARE x r` of the flank."""
    out = _ORIG_GROUND(w, g, share, p)
    if not out.any():
        return out
    r, _ = prism_r(w)
    keep = np.zeros(out.shape, bool)
    own = ~np.isnan(g["wfd"])
    wfd = np.where(own, g["wfd"], 0.0)
    rr = np.nan_to_num(r[g["cy"], g["cx"]])
    ok = own & (rr > 0) & (np.abs(g["rel"]) >= (1 - PRISM_SHARE * rr) * wfd)
    keep[g["cy"][ok], g["cx"][ok]] = True
    return out & (keep | (w.zone != 7))


if os.environ.get("CB7R_SED") == "1":
    sheets.ground = ground_sed

_STAGE3 = folds.stage3


def stage3(stem):
    """`folds.stage3` with the member every spacing reads (`w.tc`) scaled by `SPACE` (Ruling LA (aa))."""
    w = _STAGE3(stem)
    w.tc = w.tc * SPACE
    return w


folds.stage3 = stage3
cb8.FOLD_KM = 12.5 * SPACE
_WORLD = cb7.world


def world(stem):
    """`cb7.world` with the options' contacts: `warp` (the patch and the latitude read at a displaced point), `iso`
    (isograds). `w.rock0` is the stage-6 rock off the intersect ground; `w.band` the cover turned schist."""
    w = _WORLD(stem)
    gh, gw = w.E.shape
    w.band = np.zeros((gh, gw), bool)
    X, Y = planet_km(w)
    land = (w.E > cb8.E_TOE_M) & (w.S3 >= 0)
    r0 = w.rock0.copy()
    cov = np.isin(w.zone, (2, 9, 6))
    if OPTS.get("warp"):
        wx, wy = warp_of(w, X, Y, OPTS["warp"])
        w.seg = segment_np(X + wx, Y + wy, w.seed).astype(np.uint32)
        carb = {s: v[0]["carbonate"] for s, v in lith.stacks_for(w.seg, w.seed).items()}
        cap = np.isin(r0, (lith.LIMESTONE, lith.SANDSTONE))
        cc = np.vectorize(carb.get)(w.seg).astype(bool)
        r0 = np.where(cap & cov, np.where(cc, lith.LIMESTONE, lith.SANDSTONE), r0)
        # step 3's cover in structural lows: carbonate by the row's latitude, read at the displaced point
        lat = np.abs(90.0 - np.clip(Y + wy, 0, lith.PLANET_H_KM) / lith.PLANET_H_KM * 180.0)
        low = cap & ~np.isin(w.zone, (1, 2, 9, 6))
        r0 = np.where(low, np.where(lat < lith.CARBONATE_LAT_DEG, lith.LIMESTONE, lith.SANDSTONE), r0)
    if OPTS.get("iso"):
        core = w.zone == 4
        # the collision core's gneiss: its edge moved by GNEISS_HALF_KM x (n - 0.5)
        gn, sc = core & (r0 == lith.GNEISS), core & (r0 == lith.SCHIST)
        if gn.any() and sc.any():
            d_out = ndi.distance_transform_edt(~gn) * w.c          # schist cells: km past the gneiss edge
            d_in = ndi.distance_transform_edt(~sc) * w.c           # gneiss cells: km inside it
            sgn = np.where(gn, -d_in, d_out)
            shift = GNEISS_HALF_KM * (noise_at(X, Y, ISO_LATTICE_KM, GNEISS_SALT, w.seed) - 0.5)
            r0 = np.where(gn | sc, np.where(sgn < shift, lith.GNEISS, lith.SCHIST), r0)
        # every core grades into its cover through schist `ISO_KM x 2 n` wide
        dz = ndi.distance_transform_edt(~core) * w.c
        n = 0.7 * noise_at(X, Y, ISO_LATTICE_KM, ISO_SALT, w.seed) + 0.3 * noise_at(X, Y, ISO_LATTICE_KM / 4, ISO_SALT + 1, w.seed)
        wid = OPTS.get("isokm", ISO_KM) * 2 * n
        w.band = cov & land & (dz < wid) & core.any()
        w.band_g = np.where(w.band, np.clip(dz / np.maximum(wid, 1e-9), 0.0, 1.0), 0.0)   # 0 at the core, 1 at the edge
        r0 = np.where(w.band & np.isin(r0, cb7.SED), lith.SCHIST, r0)
    w.rock0 = r0
    return w


cb7.world = world
_STACKS = cb7.stacks


def stacks(w):
    """`cb7.stacks` (on `w.seg`, which `warp` displaces), with the cover turned schist in the isograd band."""
    bot, rk, t0, tc, det = _STACKS(w)
    if w.band.any():
        b = w.band[..., None] & (rk != lith.GNEISS)
        rk = np.where(b, np.int8(lith.SCHIST), rk)
    return bot, rk, t0, tc, det


cb7.stacks = stacks


def _smooth_on(cut, g, sigma_cells):
    """The cut smoothed over the intersect ground only (normalised gaussian)."""
    num = ndi.gaussian_filter(np.where(g, cut, 0.0), sigma_cells, mode="nearest")
    den = ndi.gaussian_filter(g.astype(float), sigma_cells, mode="nearest")
    return np.where(g, num / np.maximum(den, 1e-6), cut)


def sub_cell(d, g, bot, rk, r):
    """Option `sub`: a cell takes the competent member when the member's outcrop crosses it, not only when its centre
    lies in it. The cell spans the depths half-way to its 8 neighbours on the ground (`d_lo`..`d_hi`, km); a member slot
    of the stack overlapping that span gives the cell its rock. Why: a member thinner than a cell's depth range (a 0.25-0.57
    km bed on a limb that drops km across the cell) is sampled at cell centres as a dotted line, and the dots are the
    speckle; a resistant bed crossing a cell holds that cell's relief whatever its share of it (fault 2)."""
    full = np.full(g.shape, np.nan)
    full[g] = d
    hi = np.where(g, full, -np.inf)
    lo = np.where(g, full, np.inf)
    nb_hi = ndi.maximum_filter(hi, size=3, mode="nearest")[g]
    nb_lo = ndi.minimum_filter(lo, size=3, mode="nearest")[g]
    d_hi, d_lo = 0.5 * (d + nb_hi), 0.5 * (d + nb_lo)
    top = np.concatenate([np.zeros((len(d), 1)), bot[:, :-1]], 1)
    comp = np.isin(rk, (lith.LIMESTONE, lith.SANDSTONE)) & (d_lo[:, None] < bot) & (d_hi[:, None] > top)
    any_c = comp.any(1)
    first = np.argmax(comp, 1)
    out = r.copy()
    out[any_c] = rk[np.arange(len(d)), first][any_c]
    return out


LEVEL_LATTICE_KM = 250.0     # judgement: culminations and depressions a few fold lengths (60-120 km lenses) apart
LEVEL_SALT = 0x1E7E1001


def level(w, X):
    """Option `strip=X`: the share of the top weak bed already stripped before the drawn erosion, `X * n` with `n` value
    noise (0..1, `LEVEL_LATTICE_KM`, planet km) when `X` is negative (|X| its top), `X` itself when positive. Added to the
    stratigraphic depth of every intersect-ground cell, so the fold's own share still sets where each bed crops out: at
    `level` 1 the synclines' axes sit at the member's top and the crests one top-bed deeper (a breached, inverted belt);
    at 0 the crests sit at the member's top (`strat0`, a young whaleback belt). Why: fault 2's paired limb ridges, nose
    closures and synclinal mountains are the outcrop of a member at a deeper structural level than `strat0` exposes
    (cut p50 0.74 km against a top weak bed of t0 p50 2.25 km on 4242), and that level varies along a real belt's strike
    (culminations and depressions), which also turns the member's outcrop round the plunging noses."""
    if X > 0:
        return np.full(w.E.shape, X)
    Xk, Yk = planet_km(w)
    return -X * noise_at(Xk, Yk, LEVEL_LATTICE_KM, LEVEL_SALT, w.seed)


class Strat(cb7.Strat):
    """`cb7.Strat` with `lim` (the rock read under the cut smoothed on the intersect ground) and `frac` (fractured
    crystalline rock in the active belt, its own codes)."""

    def __init__(self, w, S5, ridge, on):
        super().__init__(w, S5, ridge, on)
        self.c = w.c
        self.frac = np.isin(w.zone, (3, 4, 7, 9))
        self.band = getattr(w, "band", np.zeros(w.E.shape, bool))
        self.band_g = getattr(w, "band_g", np.zeros(w.E.shape))
        X = OPTS.get("strip", 0.0)
        if X != 0.0:   # option `strip`: the structural level, see `level`
            self.z0 = self.z0 + (self.t0 * level(w, X))[self.ground]

    def rock(self, cut_m, sel=None):
        out = self.rock0.astype(np.int16).copy()
        capped = np.isin(out, (lith.LIMESTONE, lith.SANDSTONE)) & (cut_m / 1000.0 > self.tcap)
        out[capped] = lith.SHALE
        g = self.ground
        cg = _smooth_on(cut_m, g, OPTS["lim"] / self.c) if OPTS.get("lim") else cut_m
        d = self.z0 + cg[g] / 1000.0
        out[g] = cb7.rock_at(d, self.bot, self.rk)
        if OPTS.get("sub"):
            out[g] = sub_cell(d, g, self.bot, self.rk, out[g])
        if OPTS.get("grade") and getattr(self, "kappa_codes", False):   # the band's schist graded toward the cover
            m = self.band & (out == lith.SCHIST)
            out[m] = GSCHIST0 + np.minimum((self.band_g[m] * GRADE_STEPS).astype(int), GRADE_STEPS - 1)
        if OPTS.get("frac") and getattr(self, "kappa_codes", False):   # the erosion's own read: the codes KAPPA indexes
            out[self.frac & (out == lith.GRANITE)] = FGRANITE
            out[self.frac & (out == lith.GNEISS)] = FGNEISS
        return out


class SubStrat(cb7._SubStrat):
    """`cb7._SubStrat` on `Strat`'s rule."""

    def __init__(self, st, sub):
        super().__init__(st, sub)
        self.c, self.frac = st.c, st.frac[sub]
        self.band, self.band_g = st.band[sub], st.band_g[sub]
        self.kappa_codes = True   # fractured granite and gneiss keep their own codes here only (reads count them as rock)

    rock = Strat.rock


cb7.Strat, cb7._SubStrat = Strat, SubStrat
_ROCK_ON = cb7.rock_on


def prism_ground_sed(w):
    """G-R6's prism ground under (v): `sheets.ground` at W0 0 on the outer `PRISM_SHARE x r` of the forearc."""
    g = hk.geometry(w, w.S3)
    return ground_sed(w, g, cb8.shares(w, g), {"sh": 0.0, "in": 0.0}) & (w.zone == 7)


def rock_on(w, on, arm):
    """`cb7.rock_on`, the prism by (v) when the arm carries `sed`."""
    if "prism=1" in arm and "sed=1" in arm:
        return on | prism_ground_sed(w)
    return _ROCK_ON(w, on, arm)


cb7.rock_on = rock_on


def set_opts(arm):
    """The options of an arm into `OPTS` and the kappa table (`frac`)."""
    global OPTS
    OPTS = opts(arm)
    cb7.KAPPA = np.concatenate([KAPPA0, [0.0, 0.0], np.zeros(GRADE_STEPS)])
    for i in range(GRADE_STEPS):   # `grade`: kappa from schist's at the core to shale's at the band's edge (log-linear)
        g = (i + 0.5) / GRADE_STEPS
        cb7.KAPPA[GSCHIST0 + i] = KAPPA0[lith.SCHIST] ** (1 - g) * KAPPA0[lith.SHALE] ** g
    F = OPTS.get("frac", 0.0)
    cb7.KAPPA[FGRANITE] = cb7.KAPPA_REF ** F * KAPPA0[lith.GRANITE] ** (1 - F)
    cb7.KAPPA[FGNEISS] = cb7.KAPPA_REF ** F * KAPPA0[lith.GNEISS] ** (1 - F)


# ---------------------------------------------------------------- commands
def cmd_fold(stem):
    """Round 4 (`k6.build`, committed numbering) on the scaled member; saved as `f6_<stem>_<ROUND4>.npz` in CB5_OUT."""
    w = cb7.world(stem)
    g0 = hk.hov.flank.geometry(w, w.S3)
    S, fold, _ = k6.build(w, g0, ROUND4)
    np.savez_compressed(f"{sd.OUT}/f6_{stem}_{ROUND4}.npz", S=S.astype(np.float32), fold=fold.astype(np.float32), S3=w.S3.astype(np.float32))
    print(json.dumps(dict(world=stem, space=SPACE, comp=lith.COMPETENT_KM, fold_cells=int((fold > 1).sum()), fold_p50=round(float(np.median(fold[fold > 1]))))), flush=True)


def cmd_surf(stem):
    """The stage-5 surface with the sheets (`cb7.surface_of`), built once in CB5_OUT before arms run side by side."""
    w = cb7.world(stem)
    _, _, on = cb7.surface_of(w, stem, ROUND4)
    print(json.dumps(dict(world=stem, out=sd.OUT, sed=os.environ.get("CB7R_SED") == "1", sheet_cells=int(on.sum()))), flush=True)


def cmd_noise():
    """`ACCRETE_AT` measured: the (1 - ACCRETE_SHARE) quantile of the trench noise at 400 000 random planet points over 40
    seeds; and `hash_np` against `lith.hash2` on 2 000 random triples (must agree exactly)."""
    rng = np.random.default_rng(20261220)
    xs, ys, ss = rng.integers(-5000, 5000, 2000), rng.integers(-5000, 5000, 2000), rng.integers(-2 ** 31, 2 ** 31, 2000)
    bad = sum(float(hash_np(np.array([x]), np.array([y]), int(s))[0]) != lith.hash2(int(x), int(y), int(s)) for x, y, s in zip(xs, ys, ss))
    vals = []
    for seed in range(40):
        X, Y = rng.uniform(0, lith.PLANET_KM, 10_000), rng.uniform(0, lith.PLANET_H_KM, 10_000)
        vals.append(vnoise(X / TRENCH_LATTICE_KM, Y / TRENCH_LATTICE_KM, lith._i32(seed * 7919 ^ TRENCH_SALT)))
    v = np.concatenate(vals)
    print(json.dumps(dict(hash_mismatch_of_2000=int(bad), accrete_at=round(float(np.quantile(v, 1 - ACCRETE_SHARE)), 4),
                          share_over=round(float((v > np.quantile(v, 1 - ACCRETE_SHARE)).mean()), 4),
                          accretionary_share=round(float((t_of_n(v) > T_ACC_KM).mean()), 4))), flush=True)


ACCRETE_AT = 0.5433   # `cmd_noise`, measured 2026-12-20 (400 000 points over 40 seeds; re-run it to check)


def cmd_run(stem, arm):
    """`cb7.cmd_run` on one arm with its options set, then this review's reads (`reads`)."""
    set_opts(arm)
    cb7.cmd_run(stem, ROUND4, arm)
    reads(stem, arm)


def cmd_read(stem, arm):
    """`reads` alone on an arm's saved surface (no erosion): the static bars and their mutants."""
    set_opts(arm)
    reads(stem, arm)


def saved_name(arm):
    return f"{ROUND4}+{SHEETS}@{EROSION}" + ("" if arm == "blind" else f"+{arm}")


def _edge(a):
    """Cells whose value differs from a 4-neighbour's."""
    e = np.zeros(a.shape, bool)
    dy, dx = a[1:] != a[:-1], a[:, 1:] != a[:, :-1]
    e[1:] |= dy
    e[:-1] |= dy
    e[:, 1:] |= dx
    e[:, :-1] |= dx
    return e


def on_lines(w, ground):
    """Fault 3: how strongly the stage-6 rock's contacts off the intersect ground (land in a belt) follow the lookup's own
    straight lines: the share of contact cells within one cell of an un-displaced patch edge (`segment_np` at the cell's
    own point) or of the carbonate latitude, over the share of all such land within one cell of those lines (chance).
    1 is chance; rock-blind and the study's rule read well over it; `warp` brings it toward 1."""
    X, Y = planet_km(w)
    lat = np.abs(90.0 - np.clip(Y, 0, lith.PLANET_H_KM) / lith.PLANET_H_KM * 180.0)
    line = ndi.binary_dilation(_edge(segment_np(X, Y, w.seed)) | _edge(lat < lith.CARBONATE_LAT_DEG))
    land = (w.E > cb8.E_TOE_M) & (w.S3 >= 0) & (w.zone > 0) & ~ground
    con = _edge(w.rock0) & land
    chance = float((line & land).sum()) / max(int(land.sum()), 1)
    share = float((con & line).sum()) / max(int(con.sum()), 1)
    return dict(contacts=int(con.sum()), contacts_on_lines=round(share, 3), lines_chance=round(chance, 3),
                lines_enrichment=round(share / max(chance, 1e-9), 2))


PROUD_CELLS = 3          # the 3 x 3 mean: a one-cell hogback against its own flanks, not against the fold's crest


def proud(w, rk, h, land):
    """Fault 2: does the member stand proud? On fold ground (zones 2, 9, 6; land), the median of `h` minus its 3 x 3
    mean on member cells (limestone, sandstone) minus the same on weak cells (shale, fill), metres: positive where the
    member's outcrop is a ridge against the cells beside it, wherever on the fold it crops out."""
    fg = land & np.isin(w.zone, (2, 9, 6))
    tpi = h - ndi.uniform_filter(h, PROUD_CELLS, mode="nearest")
    mem = fg & np.isin(rk, (lith.LIMESTONE, lith.SANDSTONE))
    weak = fg & np.isin(rk, (lith.SHALE, cb7.FILL))
    if not mem.any() or not weak.any():
        return dict(proud_m=None)
    return dict(proud_m=round(float(np.median(tpi[mem]) - np.median(tpi[weak])), 1))


def reads(stem, arm):
    """The four faults' reads on the eroded surface of `arm`: (1) the strike valley at the crystalline core's edge,
    (2) speckle, (3) straight contacts, (4) the forearc's relief, and (v)'s accretionary share. One JSON line."""
    w = cb7.world(stem)
    S5, ridge, on = cb7.surface_of(w, stem, ROUND4)
    on_r = cb7.rock_on(w, on, arm)
    h = np.load(f"{sd.OUT}/f6_{stem}_{saved_name(arm)}.npz")["S"].astype(float)
    st = cb7.Strat(w, S5, ridge, on_r)
    rk = st.rock(np.maximum(S5 - h, 0.0))
    land = (w.E > cb8.E_TOE_M) & (w.S3 >= 0)
    out = dict(world=stem.replace("_c0+nf", ""), arm=arm, out=sd.OUT)
    out.update(valley(w, h))
    out.update(speckle(w, st, rk, land))
    out["straight_contacts"] = straight(w, rk, land)
    out.update(on_lines(w, cb7.grounds(w, ridge, on_r)[1]))
    out.update(proud(w, rk, h, land))
    s6 = cb7.stage6_read(w, st, ridge, on_r, st.rock(np.zeros(S5.shape)), S5)   # the stage-6 exposure (no cut): G4, G-B2b
    out.update(s6_crest_competent=s6.get("crest_competent"), s6_syncline_weak=s6.get("syncline_weak"))
    fa = land & (w.zone == 7)
    rel = ndi.maximum_filter(h, 9) - ndi.minimum_filter(h, 9)
    out["forearc_relief9_p50"] = round(float(np.median(rel[fa]))) if fa.any() else None
    out["forearc_relief9_p90"] = round(float(np.percentile(rel[fa], 90))) if fa.any() else None
    out["prism_cells"] = int((on_r & ~on).sum())
    r, T = prism_r(w)
    if T is not None:
        out["margin_cells_accretionary"] = round(float((T > T_ACC_KM).mean()), 3)
    print(json.dumps(out), flush=True)


def valley(w, h):
    """Fault 1: the cover's ground against the crystalline core (zone 4), profiled across strike. Cells are binned by
    their distance from the core's edge (1 km bins, -10..+30 km, negative inside the core) in 100 km pieces along the
    margin (`hk.geometry`'s arc length); in each piece the median height per bin. The strike valley is the lowest bin
    within 0-15 km; its depth is the lower of the two highest bins on either side within 15 km minus it; its width is
    the run of bins under half that depth. Medians over the pieces. Also river cells (D8 area over 300 km2) crossing
    the line 10 km out from the core per 100 km of that line, flowing away from the core (transverse rivers)."""
    from fast import p2
    core = w.zone == 4
    if not core.any():
        return {}
    cov = np.isin(w.zone, (2, 9, 6))
    land = (w.E > cb8.E_TOE_M) & (w.S3 >= 0)
    dz = np.where(core, -ndi.distance_transform_edt(core), ndi.distance_transform_edt(~core)) * w.c
    g = hk.geometry(w, w.S3)
    sarc = np.full(w.E.shape, np.nan)
    sarc[g["cy"], g["cx"]] = g["s"] + 1e5 * g["m"]
    sel = land & (core | cov) & (dz > -10) & (dz < 30) & ~np.isnan(sarc)
    piece = (sarc[sel] // 100).astype(int)
    b = np.floor(dz[sel]).astype(int) + 10
    hv = h[sel]
    depths, widths = [], []
    for p in np.unique(piece):
        k = piece == p
        prof = np.full(40, np.nan)
        for i in range(40):
            v = hv[k & (b == i)]
            if len(v) >= 10:
                prof[i] = np.median(v)
        if np.isnan(prof[10:26]).all() or np.isnan(prof).sum() > 10:
            continue
        i0 = 10 + int(np.nanargmin(prof[10:26]))
        left, right = np.nanmax(prof[max(i0 - 15, 0):i0 + 1]), np.nanmax(prof[i0:i0 + 16])
        dep = min(left, right) - prof[i0]
        if not np.isfinite(dep) or dep <= 0:
            continue
        half = prof[i0] + dep / 2
        lo = i0
        while lo > 0 and np.isfinite(prof[lo - 1]) and prof[lo - 1] < half:
            lo -= 1
        hi = i0
        while hi < 39 and np.isfinite(prof[hi + 1]) and prof[hi + 1] < half:
            hi += 1
        depths.append(dep)
        widths.append(hi - lo + 1)
    rec, acc = p2.d8(h, h < 0, w.wrap, w.c ** 2)
    line = land & (np.abs(dz - 10) < 0.5 * w.c) & cov
    rv = line & (acc > 300)
    rr = np.asarray(rec).ravel()[rv.ravel()]
    ok = rr >= 0
    ry, rx = np.divmod(rr[ok].astype(np.int64), h.shape[1])
    away = int((dz[ry, rx] > dz[rv][ok]).sum())
    km = float(line.sum() * w.c)
    return dict(valley_pieces=len(depths), valley_depth_p50=round(float(np.median(depths))) if depths else None,
                valley_width_km_p50=round(float(np.median(widths) * 1.0), 1) if widths else None,
                transverse_per_100km=round(100 * away / max(km, 1), 2))


def speckle(w, st, rk, land):
    """Fault 2 on the fold ground: the share of competent-member cells in 8-connected bodies of 3 cells or fewer, and
    the bodies' median size; the share of competent cells."""
    fg = np.isin(w.zone, folds.FOLDED) & land
    comp = np.isin(rk, (lith.LIMESTONE, lith.SANDSTONE)) & fg
    lab, n = ndi.label(comp, structure=np.ones((3, 3)))
    if n == 0:
        return dict(speckle_share=None)
    size = np.bincount(lab.ravel())[1:]
    small = size <= 3
    return dict(speckle_share=round(float(size[small].sum() / size.sum()), 3), member_bodies=int(n),
                member_body_cells_p50=float(np.median(size)), member_share_fold=round(float(comp.sum() / max(fg.sum(), 1)), 3))


STRAIGHT_KM = 30.0       # judgement: a lattice edge runs straight for 100+ km; `warp`'s shortest octave is 30 km
STRAIGHT_VAR = 1.0       # cell^2: the scatter across a line marked on both its sides (two rows, 0.25) plus a staircase


def straight(w, rk, land, radius_km=STRAIGHT_KM):
    """Fault 3: the share of rock-contact cells (a 4-neighbour of another rock class, land) whose contact cells within
    `radius_km` lie on one straight line: the smaller eigenvalue of their scatter under `STRAIGHT_VAR` and the larger at
    least r^2 / 6 (a line at least 1.4 r long: points on a segment of length L scatter L^2 / 12 along it), 12 or more
    cells. Classes: crystalline (granite, gneiss), schist, carbonate, clastic (sandstone), weak (shale, fill, salt)."""
    cls = np.full(rk.shape, -1)
    for k, rs in enumerate(((lith.GRANITE, lith.GNEISS, FGRANITE, FGNEISS), (lith.SCHIST,), (lith.LIMESTONE,), (lith.SANDSTONE,),
                            (lith.SHALE, cb7.FILL, cb7.SALT_R))):
        cls[np.isin(rk, rs)] = k
    m = land & (cls >= 0)
    con = np.zeros(rk.shape, bool)
    d = (cls[1:, :] != cls[:-1, :]) & m[1:, :] & m[:-1, :]
    con[1:, :] |= d
    con[:-1, :] |= d
    d = (cls[:, 1:] != cls[:, :-1]) & m[:, 1:] & m[:, :-1]
    con[:, 1:] |= d
    con[:, :-1] |= d
    ys, xs = np.nonzero(con)
    if len(xs) < 50:
        return None
    pts = np.stack([xs, ys], 1).astype(float)
    tree = cKDTree(pts)
    r = radius_km / w.c
    rng = np.random.default_rng(7)
    pick = rng.choice(len(pts), min(6000, len(pts)), replace=False)
    lin = []
    for i in pick:
        nb = tree.query_ball_point(pts[i], r)
        if len(nb) < 12:
            continue
        q = pts[nb] - pts[nb].mean(0)
        ev = np.linalg.eigvalsh(q.T @ q / len(nb))
        lin.append(ev[0] < STRAIGHT_VAR and ev[1] >= r * r / 6.0)
    return round(float(np.mean(lin)), 3) if lin else None


PALETTE = dict(cb7.PALETTE)
PALETTE[FGRANITE], PALETTE[FGNEISS] = cb7.PALETTE[lith.GRANITE], cb7.PALETTE[lith.GNEISS]


def cmd_frame(name, stem, at, *cols):
    """Per column (`<out dir>:<arm>`, `blind` for rock-blind): hillshade x1, x4 from `y,x`, and x4 with the rock
    (limestone cream, sandstone tan, shale purple, fill khaki, gneiss grey, schist green, granite red)."""
    from PIL import Image
    import frames
    y, x = (int(v) for v in at.split(","))
    tiles = []
    for col in cols:
        out_dir, arm = col.rsplit(":", 1)
        sd.OUT = out_dir
        set_opts(arm)
        w = cb7.world(stem)
        S5, ridge, on = cb7.surface_of(w, stem, ROUND4)
        on_r = cb7.rock_on(w, on, arm)
        z = np.load(f"{sd.OUT}/f6_{stem}_{saved_name(arm)}.npz")
        h = np.where(z["S3"] < 0, -50.0, np.maximum(z["S"], 0.5)).astype(float)
        st = cb7.Strat(w, S5, ridge, on_r)
        rk = st.rock(np.maximum(S5 - z["S"].astype(float), 0.0))
        gh, gw = h.shape
        near = (y, y + gh // 4, x, x + gw // 4)
        shade = frames.panel(h, w.c, near)
        rgb = np.asarray(shade, float).copy()
        sub = rk[near[0]:near[1], near[2]:near[3]]
        land = ((h >= 0) & (w.E > cb8.E_TOE_M))[near[0]:near[1], near[2]:near[3]]
        for code, colr in PALETTE.items():
            m = land & (sub == code)
            rgb[m] = 0.45 * rgb[m] + 0.55 * np.array(colr, float)
        lab = os.path.basename(out_dir.rstrip("/")) + ":" + arm
        tiles.append([frames.tile(frames.panel(h, w.c, (0, gh, 0, gw)), f"{stem.replace('_c0+nf', '')} {lab}, x1"),
                      frames.tile(shade, f"{lab}, x4"), frames.tile(rgb, f"{lab}, x4, rock")])
    W = sum(c[0].width + 6 for c in tiles)
    H = sum(t.height + 6 for t in tiles[0])
    im = Image.new("RGB", (W, H), "white")
    for i, c in enumerate(tiles):
        yy = 0
        for t in c:
            im.paste(t, (i * (t.width + 6), yy))
            yy += t.height + 6
    os.makedirs(f"{HERE}/frames", exist_ok=True)
    im.save(f"{HERE}/frames/{name}.jpg", quality=72, optimize=True)
    print(name, im.size, flush=True)


def cmd_crop(name, stem, box, *cols):
    """frames/<name>.jpg: per column (`<out dir>:<arm>`), a hillshade crop of `y0,y1,x0,x1` (cells, 3x), plain and with
    the competent member tinted orange and the resistant side of every strong contact (kappa ratio 3 or more across a
    3 x 3, kappa at most 0.5) in red. `blind` reads the rock of `rock=1+prism=1` on the rock-blind surface."""
    from PIL import Image
    y0, y1, x0, x1 = (int(v) for v in box.split(","))
    rows = []
    for col in cols:
        out_dir, arm = col.rsplit(":", 1)
        sd.OUT = out_dir
        a2 = arm if arm != "blind" else "rock=1+prism=1"
        set_opts(a2)
        w = cb7.world(stem)
        S5, ridge, on = cb7.surface_of(w, stem, ROUND4)
        on_r = cb7.rock_on(w, on, a2)
        h = np.load(f"{out_dir}/f6_{stem}_{saved_name(arm)}.npz")["S"].astype(float)
        rk = cb7.Strat(w, S5, ridge, on_r).rock(np.maximum(S5 - h, 0.0))
        k = KAPPA0[np.minimum(rk, len(KAPPA0) - 1)]
        land = (w.E > cb8.E_TOE_M) & (w.S3 >= 0)
        hard = land & (ndi.maximum_filter(k, 3) / ndi.minimum_filter(k, 3) >= 3.0) & (k <= 0.5)
        sub = (slice(y0, y1), slice(x0, x1))
        dy, dx = np.gradient(h[sub], w.c * 1000)
        shade = np.clip(0.55 + 3.0 * (-dx * 0.7071 - dy * 0.7071) / np.sqrt(1 + dx * dx + dy * dy), 0, 1)
        g = np.stack([shade] * 3, -1) * 255
        t = g.copy()
        m = np.isin(rk[sub], (lith.LIMESTONE, lith.SANDSTONE))
        t[m] = 0.55 * t[m] + 0.45 * np.array((240, 150, 40))
        t[hard[sub]] = (230, 60, 60)
        sea = w.S3[sub] < 0
        g[sea] = t[sea] = (40, 70, 140)
        pad = lambda a: np.pad(a, ((3, 3), (3, 3), (0, 0)), constant_values=255)  # noqa: E731
        rows.append(np.concatenate([pad(g), pad(t)], 1))
    im = np.concatenate(rows, 0).astype(np.uint8)
    Image.fromarray(im).resize((im.shape[1] * 3, im.shape[0] * 3), Image.BILINEAR).save(f"{HERE}/frames/{name}.jpg", quality=80)
    print(name, im.shape)


def cmd_mutant(name, old, new, *argv):
    """A named literal mutant: this file with `old` (exactly once) replaced by `new`, written beside it as
    `_mut_<name>.py`, run with `argv` (`run <stem> <arm>` or `read <stem> <arm>`) in CB5_OUT (give the mutant its own),
    deleted in `finally`. Prints the mutant's JSON lines tagged with its name. The source file is never edited."""
    import subprocess
    src = open(os.path.abspath(__file__), encoding="utf-8").read()
    assert src.count(old) == 1, f"{name}: the literal occurs {src.count(old)} times"
    path = os.path.join(HERE, f"_mut_{name}.py")
    try:
        with open(path, "w", encoding="utf-8", newline="") as f:
            f.write(src.replace(old, new))
        r = subprocess.run([sys.executable, "-I", path, *argv], capture_output=True, text=True, env=os.environ.copy())
        for line in r.stdout.splitlines():
            if line.startswith("{"):
                print(json.dumps(dict(mutant=name, **json.loads(line))), flush=True)
        if r.returncode:
            print(r.stderr[-2000:], file=sys.stderr)
    finally:
        os.remove(path)


if __name__ == "__main__":
    dict(fold=cmd_fold, surf=cmd_surf, run=cmd_run, frame=cmd_frame, noise=cmd_noise, read=cmd_read, crop=cmd_crop, mutant=cmd_mutant)[sys.argv[1]](*sys.argv[2:])
