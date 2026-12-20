"""CB-7's wider-outcrop study and zone warp (Ruling LA (af) items 3 and 4, 2026-12-20): `cb7r.py`'s review arm with two
outcrop options and the basement arch's warped zone lookup, each behind its own option so it can be read alone.

    python cb7w.py run <stem> <arm>                         # build, erode (CB-8 `net+smooth`), drain, read: JSON lines
    python cb7w.py wread <stem> <ref arm> <out>:<arm>...     # the outcrop reads on saved surfaces, masks from <ref arm>
    python cb7w.py frame | crop ...                          # `cb7r.cmd_frame` / `cmd_crop` with this file's options
    python cb7w.py lbb5 <stem> <out>:<arm>...                # G5 restated (gneiss only) at stages 6 and 7, and its mutant
    python cb7w.py rockbox <name> <stem> <y0,y1,x0,x1> [z:]<out>:<arm>...   # frames/<name>.jpg: hillshade and rock crops
    python cb7w.py limb <stem>...                           # the folds' own mean limb dip, atan(2 t0 / L) (`LIMB_DIP_DEG`)
    python cb7w.py zcheck <stem>                            # cells zone 3 gains and loses under the warp (`warped_zone`)
    python cb7w.py zframe <name> <stem> <y0,y1,x0,x1> [km]...  # frames/<name>.jpg: the zones dumped and warped
    python cb7w.py zfold <stem> | zsurf <stem>               # round 4's folds and the sheets on the warped zones (`zwarp`)
    python cb7w.py mutant <name> <old> <new> <cmd> <args>... # a named literal mutant of this file, run once

**The review's arm** (README section 12): `rock=1+prism=1+sed=1+warp=40+iso=1+frac=0.5+sub=1+strip=-1.0`. This study adds:

- `dip=<deg>` (item 3, "outcrop width from dip and thickness"): on the intersect ground a cell also takes the competent
  member when its depth `d` lies within `(tc / 2) x max(1, |grad d| / sin(dip))` of the member's middle depth (`tc` the
  member's thickness, `|grad d|` the depth's gradient in km per km, `d` >= 0 only). A bed of true thickness `t` dipping
  `theta` crops out `t / sin(theta)` wide on level ground (the outcrop-width relation of every structural-geology text);
  `|grad d|` is the dip the depth rule implies, and where it is steeper than `dip` the outcrop is drawn as wide as the
  bed would crop out at `dip`. Why: the depth rule puts the top weak bed's whole `t0` (p50 2.25 km) into each lens's
  foot, so the member crops out where the implied dip is steep (|grad d| p90 0.96-1.04, over 1, steeper than 45 degrees,
  on 8-11 % of its cells) and its outcrop is one or two cells wide at 1 600 km. `LIMB_DIP_DEG` is the folds' own mean limb dip.
- `ks=<km>` (item 3, "smoothing of the rock field before it scales erosion"): the erosion's rock factor
  `(kappa / KAPPA_REF) ** c` is averaged in log over a gaussian of `ks` km (normalised over the erosion's free cells)
  before it scales each step's incision. Why: a resistant bed's blocks armour the weak slope below it (Glade, Anderson
  and Tucker 2017: "The hard layer releases resistant blocks that then armor the underlying rock from weathering",
  GSA 2016 abstract, opened), so a hard bed's resistance reaches past its own outcrop; and a one-cell contrast is the
  raster's, not the rock's.
- `rnet=1` (item 3, the pick): the erosion's rock factor read at the erosion network's resolution (`rock_on_net`): its
  log meaned over CB-8's `net` blocks (1.5625 km, Ruling LA (l)) and interpolated bilinearly between block centres, the
  operator `cb8.net_area` already applies to the drained area under `smooth`. Why: the network that sets how hard each
  place is cut resolves 1.5625 km (LA (l)); detail finer than that on 800 and 1 600 km maps is left to a later pass (LA
  (m)), and a rock factor finer than the network etches the member's outcrop and the band's edge into cell-wide lines.
  On a 3 200 km map the block is the cell, so the option changes nothing there by construction.
- `zwarp=1` (item 4): the belt's basement share `b` (`belt.rs`'s `p_basement`, which draws zone 3 where `b` >= 0.5 and
  blends the thin and thick profiles by `b`) read at the cell's point displaced by G-R10's warp. The prototype samples
  the dumped zone at the warped point (`warped_zone`: exact for where zone 3's edge goes) and moves the zone, the
  stage-6 rock that follows it and, rebuilt on them (`zfold`, `zsurf`), the folds and sheets; the heights' blend by `b`
  across the edge is the Rust's alone (README 13.4).

Needs CB5_FIELDS and CB5_OUT (this lane's own scratch; `CB7R_SED=1` for the sed arms, as in `cb7r.py`). Nothing here is
engine code. Must never: write outside CB5_OUT and this folder; choose a constant per world or per flank; read a river.
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import cb7r  # noqa: E402

np, cb7, ndi, lith, sd, cb8 = cb7r.np, cb7r.cb7, cb7r.ndi, cb7r.lith, cb7r.sd, cb7r.cb8

LIMB_DIP_DEG = 18.0      # the drawn folds' own mean limb dip, atan(2 t0 / L), L = 27 x the member (x 1.15 on salt): p50
                         # 17.4 deg on 3 200 km 4242's fold ground, 17.9 deg on 1 600 km 71077345's (`limb`, measured
                         # 2026-12-20); the arm's `dip=<deg>` is read, this names the value the study picked
MEMBER = (lith.LIMESTONE, lith.SANDSTONE)


def O():
    """The options of the arm `cb7r.set_opts` last set (read at call time: `set_opts` rebinds `cb7r.OPTS`)."""
    return cb7r.OPTS


# ---------------------------------------------------------------- option `dip`: the outcrop at a limited dip
def grad_km(full, c):
    """|grad| of a field in km per km, NaN off its ground: central differences where both neighbours are on the ground,
    one-sided where one is, 0 where neither (the Rust's rule, section 11.11 G-R15)."""
    def axis(a, ax):
        p, m = np.roll(a, -1, ax), np.roll(a, 1, ax)
        sl = [slice(None)] * 2
        sl[ax] = -1
        p[tuple(sl)] = np.nan
        sl[ax] = 0
        m[tuple(sl)] = np.nan
        both = np.isfinite(p) & np.isfinite(m)
        out = np.where(both, (p - m) / (2 * c), np.where(np.isfinite(p), (p - a) / c, np.where(np.isfinite(m), (a - m) / c, 0.0)))
        return np.where(np.isfinite(a), out, np.nan)
    return np.hypot(axis(full, 0), axis(full, 1))


def dip_member(self, d, out_g):
    """Option `dip`: cells of the intersect ground (flat over `self.ground`, depths `d` km) whose depth lies within
    `(tc / 2) x max(1, |grad d| / sin(dip))` of a member slot's middle take that slot's rock (the first such slot), where
    `d` >= 0. Everything else keeps `out_g`."""
    s = np.sin(np.radians(O()["dip"]))
    full = np.full(self.ground.shape, np.nan)
    full[self.ground] = d
    G = grad_km(full, self.c)[self.ground]
    top = np.concatenate([np.zeros((len(d), 1)), self.bot[:, :-1]], 1)
    half = 0.5 * (self.bot - top)
    mid = top + half
    reach = half * np.maximum(1.0, G / s)[:, None]
    comp = np.isin(self.rk, MEMBER) & np.isfinite(self.bot) & (np.abs(d[:, None] - mid) < reach) & (d >= 0)[:, None]
    any_c = comp.any(1)
    out = out_g.copy()
    out[any_c] = self.rk[np.arange(len(d)), np.argmax(comp, 1)][any_c]
    return out


_ROCK = cb7r.Strat.rock


def rock(self, cut_m, sel=None):
    """`cb7r.Strat.rock`, then option `dip` on the intersect ground (the depth as `cb7r` reads it: the stage-6 depth,
    level included, plus the cut)."""
    out = _ROCK(self, cut_m, sel)
    if O().get("dip"):
        g = self.ground
        out[g] = dip_member(self, self.z0 + cut_m[g] / 1000.0, out[g])
    return out


cb7r.Strat.rock = rock
cb7r.SubStrat.rock = rock

# ---------------------------------------------------------------- option `ks`: the rock factor smoothed in km
_REAL_INCISE = cb8._incise
_WIN = {}


def rock_on_net(lk, fr, y0, x0, k):
    """Option `rnet`: the log rock factor `lk` (2-D over the erosion's window, corner `y0, x0` in map cells) read at the
    erosion network's resolution, by the operator `cb8.net_area` applies to `A^m` under `smooth`: the mean over each
    `k x k` block of the free cells (blocks anchored to the map's cell 0), a block with no free cell taking its nearest
    free block's value, then bilinear between block centres (`ndi.zoom`, order 1, `grid_mode`). `k` 1 returns `lk`."""
    if k <= 1:
        return lk
    gh, gw = lk.shape
    py, px = y0 % k, x0 % k
    pad = ((py, (-(gh + py)) % k), (px, (-(gw + px)) % k))
    L = np.pad(np.where(fr, lk, 0.0), pad, mode="constant")
    F = np.pad(fr.astype(float), pad, mode="constant")
    bh, bw = L.shape[0] // k, L.shape[1] // k
    num, den = L.reshape(bh, k, bw, k).sum((1, 3)), F.reshape(bh, k, bw, k).sum((1, 3))
    fb = den > 0
    lb = np.where(fb, num / np.maximum(den, 1e-9), 0.0)
    if (~fb).any() and fb.any():
        _, (iy, ix) = ndi.distance_transform_edt(~fb, return_indices=True)
        lb = lb[iy, ix]
    return ndi.zoom(lb, k, order=1, mode="nearest", grid_mode=True)[py:py + gh, px:px + gw]


def incise_ks(h, order, rec, a, K, m, cc, gw, kp, ac):
    """`cb8._incise` with option `ks` (the per-cell rock factor `kp`, flat over the erosion's window, averaged in log over
    a gaussian of `ks` km, normalised over the free cells) or option `rnet` (`rock_on_net` at the network's `net` km),
    before the step. Off: `kp` untouched."""
    if O().get("rnet") and _WIN:
        sh, fr = _WIN["shape"], _WIN["free"]
        k = int(round(float(cb8.parse(cb7.EROSION)[1]["net"]) / cc))
        lk = rock_on_net(np.log(np.asarray(kp, float)).reshape(sh), fr, _WIN["y0"], _WIN["x0"], k)
        kp = np.where(fr, np.exp(lk), np.asarray(kp, float).reshape(sh)).ravel()
    ks = O().get("ks")
    if ks and _WIN:
        sh, fr = _WIN["shape"], _WIN["free"]
        lk = np.log(np.asarray(kp, float)).reshape(sh)
        sig = ks / cc
        num = ndi.gaussian_filter(np.where(fr, lk, 0.0), sig, mode="nearest")
        den = ndi.gaussian_filter(fr.astype(float), sig, mode="nearest")
        kp = np.where(fr, np.exp(num / np.maximum(den, 1e-9)), np.exp(lk)).ravel()
    return _REAL_INCISE(h, order, rec, a, K, m, cc, gw, kp, ac)


_ERODE = cb7.erode


def erode(w, stem, S5, ridge, on, c):
    """`cb7.erode` with `incise_ks` under its rock hook (the erosion's window recorded for the smoothing)."""
    free = cb8.free_mask(w)
    ys, xs = np.nonzero(free)
    sub = (slice(ys.min() - 1, ys.max() + 2), slice(xs.min() - 1, xs.max() + 2))
    _WIN.update(shape=free[sub].shape, free=free[sub], y0=int(ys.min() - 1), x0=int(xs.min() - 1))
    cb8._incise = incise_ks
    try:
        return _ERODE(w, stem, S5, ridge, on, c)
    finally:
        cb8._incise = _REAL_INCISE
        _WIN.clear()


cb7.erode = erode


# ---------------------------------------------------------------- option `zwarp`: zone 3 read at a warped point
def warp_cells(w, amp_km):
    """Each cell's point displaced by G-R10's warp (`cb7r.warp_of`, `amp_km` km), in (row, column) cells, clamped to the
    grid, rounded to the nearest cell."""
    X, Y = cb7r.planet_km(w)
    wx, wy = cb7r.warp_of(w, X, Y, amp_km)
    gh, gw = w.E.shape
    yy, xx = np.mgrid[0:gh, 0:gw].astype(float)
    return (np.clip(np.rint(yy + wy / w.c), 0, gh - 1).astype(np.int64),
            np.clip(np.rint(xx + wx / w.c), 0, gw - 1).astype(np.int64))


def warped_zone(w, amp_km=40.0):
    """Zone 3 moved as `belt.rs` would move it with its basement share `b` read at the warped point. Zone 3 is
    `b >= 0.5` on the thin profile's ground (zones 1, 2, 6, 9 otherwise), so `{p : b(p + w(p)) >= 0.5}` is
    `{p : p + w(p) in zone 3}` whatever `b`'s ramp: the prototype samples the dumped zone at the warped point. A thin-profile
    cell whose warped point is zone 3 turns 3; a zone-3 cell whose warped point is a thin-profile zone takes the thin
    profile's zone at its own place, read from the nearest thin-profile cell (the profile depends on the distance from
    the margin only, and across zone 3's edge that is the same distance). A warped point on any other zone (the core,
    sea, beyond the belt) leaves the cell as it was. (`basement_share`, rebuilding `p_basement` from the margins,
    agreed with the dumped zone 3 on only 0.89 of 4242's belt cells: one Euclidean transform over all margins is not
    the Rust's per-pair chamfer, so it was dropped for this exact identity.)"""
    iy, ix = warp_cells(w, amp_km)
    zw = w.zone[iy, ix]
    thin_z = (1, 2, 6, 9)
    z = w.zone.copy()
    to3 = np.isin(z, thin_z) & (zw == 3)
    from3 = (z == 3) & np.isin(zw, thin_z)
    _, (ny_, nx_) = ndi.distance_transform_edt(~np.isin(w.zone, thin_z), return_indices=True)
    z[from3] = w.zone[ny_[from3], nx_[from3]]
    z[to3] = 3
    return z


_WORLD = cb7.world


def world(stem):
    """`cb7.world` (with `cb7r`'s contacts); under `CB7W_ZWARP=1` its zones are the warped ones (`stage3` warps them
    as round 4's folds read them), and a cell whose zone 3 membership changed takes the stage-6 rock of the nearest cell
    of its new kind in the dump (zone 3, or the thin profile's zones 1, 2, 6, 9: an arch's granite or its LB-4 cap, or
    the cover's rock). The environment, not the arm, since the folds and sheets are rebuilt on it (`zfold`, `zsurf`)."""
    w = _WORLD(stem)
    if os.environ.get("CB7W_ZWARP") == "1":
        old, z = w.zone_dump, w.zone
        r0 = w.rock0.copy()
        for kind, cells in ((old == 3, (z == 3) & (old != 3)), (np.isin(old, (1, 2, 6, 9)), (old == 3) & (z != 3))):
            _, (iy, ix) = ndi.distance_transform_edt(~kind, return_indices=True)
            r0[cells] = w.rock0[iy[cells], ix[cells]]
        w.rock0 = r0
    return w


cb7.world = world
_STAGE3 = cb7r.folds.stage3


def stage3(stem):
    """`folds.stage3` (spacing coupled, `cb7r.stage3`) with the warped zones under `CB7W_ZWARP=1` (the dumped ones kept as
    `w.zone_dump`), so round 4's folds, the sheets and the rock all read them."""
    w = _STAGE3(stem)
    if os.environ.get("CB7W_ZWARP") == "1":
        w.zone_dump = w.zone
        w.zone = warped_zone(w)
    return w


cb7r.folds.stage3 = stage3


# ---------------------------------------------------------------- reads
def one_cell(mem):
    """Member cells not in any 2 x 2 block of member cells: the parts of an outcrop one cell wide."""
    blk = mem[1:, 1:] & mem[:-1, 1:] & mem[1:, :-1] & mem[:-1, :-1]
    in2 = np.zeros_like(mem)
    in2[1:, 1:] |= blk
    in2[:-1, 1:] |= blk
    in2[1:, :-1] |= blk
    in2[:-1, :-1] |= blk
    return mem & ~in2


def width_km(mem, c):
    """Per member cell, the outcrop's local width in km: twice the largest distance to its edge (EDT) within 2 cells."""
    e = ndi.distance_transform_edt(mem)
    return 2.0 * ndi.maximum_filter(e, 5) * c - c


def cmd_wread(stem, ref, *cols):
    """The outcrop reads per column (`<out dir>:<arm>`, `blind` rock-blind) on fold ground (zones 2, 9, 6; land): the
    member's one-cell share and outcrop width p50 (km), its 3 x 3 relief against weak cells (`cb7r.proud`), the p95 of
    |h - 3 x 3 mean| (m) on fold ground and on the isograd band's outer edge (cells within one cell of it, cover land;
    the band from `ref`), and G6 (relief on competent over weak, 9 x 9, over the same on the rock-blind column with this
    column's rock). The rock of `blind` is `ref`'s under blind's cut."""
    cb7r.set_opts(ref)
    wr = cb7.world(stem)
    band = wr.band
    land = (wr.E > cb8.E_TOE_M) & (wr.S3 >= 0)
    cov = np.isin(wr.zone, (2, 9, 6)) & land
    edge = ndi.binary_dilation(band) & ndi.binary_dilation(cov & ~band) & cov
    fg = np.isin(wr.zone, (2, 9, 6)) & land
    free = cb8.free_mask(wr)
    rel9 = lambda x: ndi.maximum_filter(x, 9) - ndi.minimum_filter(x, 9)  # noqa: E731
    tpi = lambda x: np.abs(x - ndi.uniform_filter(x, 3, mode="nearest"))  # noqa: E731
    hb = None
    for col in cols:
        out_dir, arm = col.rsplit(":", 1)
        sd.OUT = out_dir
        a2 = ref if arm == "blind" else arm
        cb7r.set_opts(a2)
        w = cb7.world(stem)
        S5, ridge, on = cb7.surface_of(w, stem, cb7r.ROUND4)
        on_r = cb7.rock_on(w, on, a2)
        h = np.load(f"{out_dir}/f6_{stem}_{cb7r.saved_name(arm)}.npz")["S"].astype(float)
        if arm == "blind":
            hb = h
        st = cb7.Strat(w, S5, ridge, on_r)
        rk = st.rock(np.maximum(S5 - h, 0.0))
        mem = np.isin(rk, MEMBER) & fg
        weak = np.isin(rk, (lith.SHALE, cb7.FILL)) & fg
        wk = width_km(mem, w.c)[mem]
        g = st.ground & free
        comp = np.isin(rk, MEMBER)
        r9 = rel9(h)
        ratio = float(np.median(r9[g & comp]) / max(np.median(r9[g & ~comp]), 1e-9))
        g6 = None
        if hb is not None:
            rb = cb7.Strat(w, S5, ridge, on_r).rock(np.maximum(S5 - hb, 0.0))
            cb_ = np.isin(rb, MEMBER)
            rb9 = rel9(hb)
            g6 = round(ratio / max(float(np.median(rb9[g & cb_]) / max(np.median(rb9[g & ~cb_]), 1e-9)), 1e-9), 3)
        t = tpi(h)
        print(json.dumps(dict(read="wread", world=stem.replace("_c0+nf", ""), col=col.rsplit("/", 1)[-1][-90:], arm=arm,
                              one_cell_share=round(float(one_cell(mem).sum() / max(mem.sum(), 1)), 3),
                              width_km_p=[round(float(v), 2) for v in np.percentile(wk, (10, 25, 50))] if len(wk) else None,
                              member_share=round(float(mem.sum() / max(fg.sum(), 1)), 3),
                              **cb7r.proud(w, rk, h, land),
                              tpi95_fold=round(float(np.percentile(t[fg], 95)), 1),
                              tpi95_band_edge=round(float(np.percentile(t[edge], 95)), 1) if edge.any() else None,
                              relief9_comp_weak=round(ratio, 3), g6=g6)), flush=True)


def cmd_lbb5(stem, *cols):
    """G5 restated (Ruling LA (af) (1)): on fold-belt land (zone 2), the cover's share (sedimentary, or schist inside G-R11's
    isograd band: metamorphosed cover) and gneiss's share, at stage 6 and after stage 7, per column (`<out dir>:<arm>`);
    and the bar's mutant, the cut read in metres as km (`cut x 1000`), which must put gneiss over 10 %."""
    for col in cols:
        out_dir, arm = col.rsplit(":", 1)
        sd.OUT = out_dir
        cb7r.set_opts(arm)
        w = cb7.world(stem)
        S5, ridge, on = cb7.surface_of(w, stem, cb7r.ROUND4)
        on_r = cb7.rock_on(w, on, arm)
        h = np.load(f"{out_dir}/f6_{stem}_{cb7r.saved_name(arm)}.npz")["S"].astype(float)
        st = cb7.Strat(w, S5, ridge, on_r)
        z2 = (w.zone == 2) & (w.E > cb8.E_TOE_M) & (w.S3 >= 0)
        cut = np.maximum(S5 - h, 0.0)
        out = dict(read="lbb5", world=stem.replace("_c0+nf", ""), arm=arm, cells=int(z2.sum()))
        for tag, rk in (("s6", st.rock(np.zeros(S5.shape))), ("s7", st.rock(cut)), ("mut_m_as_km", st.rock(cut * 1000.0))):
            cover = np.isin(rk, cb7.SED) | ((rk == lith.SCHIST) & w.band)
            out[tag] = dict(cover=round(float(cover[z2].mean()), 3), gneiss=round(float((rk == lith.GNEISS)[z2].mean()), 3),
                            schist=round(float((rk == lith.SCHIST)[z2].mean()), 3))
        print(json.dumps(out), flush=True)


def cmd_limb(*stems):
    """`LIMB_DIP_DEG` measured: on fold ground (land) where the stack starts with a weak bed (`t0` > 0), the folds' mean
    limb dip `atan(2 t0 / L)`, `L` = 27 x the member (x 1.15 on salt) as the folds' spacing; p25, p50, p75 in degrees."""
    for stem in stems:
        cb7r.set_opts("rock=1")
        w = cb7.world(stem)
        _, _, t0, tc, det = cb7.stacks(w)
        land = (w.E > cb8.E_TOE_M) & (w.S3 >= 0)
        fg = np.isin(w.zone, (2, 9, 6)) & land & (t0 > 0)
        L = 27.0 * tc * np.where(det == lith.SALT_DET, 1.15, 1.0)
        dip = np.degrees(np.arctan(2 * t0[fg] / L[fg]))
        print(json.dumps(dict(read="limb", world=stem.replace("_c0+nf", ""), cells=int(fg.sum()),
                              dip_p25_50_75=[round(float(v), 1) for v in np.percentile(dip, (25, 50, 75))],
                              t0_p50=round(float(np.median(t0[fg])), 2), tc_p50=round(float(np.median(tc[fg])), 3))), flush=True)


def cmd_zcheck(stem):
    """Zone 3 under the warp: its cells, the cells it gains and loses, and zone 3's edge against the thin profile's zones
    (cells of zone 3 with a 4-neighbour in zones 1, 2, 6, 9) before and after."""
    cb7r.set_opts("rock=1")
    w = _WORLD(stem)
    z = warped_zone(w)
    edge = lambda zz: int(((zz == 3) & ndi.binary_dilation(np.isin(zz, (1, 2, 6, 9)))).sum())  # noqa: E731
    print(json.dumps(dict(read="zcheck", world=stem.replace("_c0+nf", ""), zone3=int((w.zone == 3).sum()),
                          to3=int(((z == 3) & (w.zone != 3)).sum()), from3=int(((w.zone == 3) & (z != 3)).sum()),
                          edge_before=edge(w.zone), edge_after=edge(z))), flush=True)


def cmd_zframe(name, stem, box, *amps):
    """frames/<name>.jpg: the zones in a box (`y0,y1,x0,x1`), dumped, then warped at each amplitude in km (default 40)
    side by side (zone 3 red, the fold belt purple, the internal zone tan, the basin blue-grey, the core grey), 3x."""
    from PIL import Image
    cb7r.set_opts("rock=1")
    w = _WORLD(stem)
    y0, y1, x0, x1 = (int(v) for v in box.split(","))
    pal = {0: (235, 235, 225), 1: (215, 190, 140), 2: (150, 120, 190), 3: (210, 80, 70), 4: (120, 120, 120), 6: (150, 165, 185),
           7: (240, 170, 200), 8: (60, 60, 110), 9: (120, 170, 120)}
    tiles = []
    for zz in [w.zone] + [warped_zone(w, float(a)) for a in (amps or ("40",))]:
        sub = zz[y0:y1, x0:x1]
        rgb = np.full(sub.shape + (3,), 255, np.uint8)
        for k, c in pal.items():
            rgb[sub == k] = c
        rgb[w.S3[y0:y1, x0:x1] < 0] = (40, 70, 140)
        tiles.append(np.pad(rgb, ((3, 3), (3, 3), (0, 0)), constant_values=255))
    im = np.concatenate(tiles, 1)
    Image.fromarray(im).resize((im.shape[1] * 3, im.shape[0] * 3), Image.NEAREST).save(f"{HERE}/frames/{name}.jpg", quality=85)
    print(name, im.shape, flush=True)


def cmd_rockbox(name, stem, box, *cols):
    """frames/<name>.jpg: per column (`[z:]<out dir>:<arm>`; `z:` turns `CB7W_ZWARP` on for that column), a hillshade crop
    of `y0,y1,x0,x1` (cells, 3x) plain and with the rock in `cb7r.PALETTE` (granite red, gneiss grey, schist green,
    limestone cream, sandstone tan, shale purple, fill khaki), side by side; columns stacked top to bottom."""
    from PIL import Image
    y0, y1, x0, x1 = (int(v) for v in box.split(","))
    rows = []
    for col in cols:
        os.environ["CB7W_ZWARP"] = "1" if col.startswith("z:") else "0"
        out_dir, arm = col[2:].rsplit(":", 1) if col.startswith("z:") else col.rsplit(":", 1)
        sd.OUT = out_dir
        a2 = arm if arm != "blind" else "rock=1+prism=1"
        cb7r.set_opts(a2)
        w = cb7.world(stem)
        S5, ridge, on = cb7.surface_of(w, stem, cb7r.ROUND4)
        on_r = cb7.rock_on(w, on, a2)
        h = np.load(f"{out_dir}/f6_{stem}_{cb7r.saved_name(arm)}.npz")["S"].astype(float)
        rk = cb7.Strat(w, S5, ridge, on_r).rock(np.maximum(S5 - h, 0.0))
        sub = (slice(y0, y1), slice(x0, x1))
        dy, dx = np.gradient(h[sub], w.c * 1000)
        shade = np.clip(0.55 + 3.0 * (-dx * 0.7071 - dy * 0.7071) / np.sqrt(1 + dx * dx + dy * dy), 0, 1)
        g = np.stack([shade] * 3, -1) * 255
        t = g.copy()
        land = ((w.E > cb8.E_TOE_M) & (w.S3 >= 0))[sub]
        for code, colr in cb7r.PALETTE.items():
            m = land & (rk[sub] == code)
            t[m] = 0.45 * t[m] + 0.55 * np.array(colr, float)
        sea = w.S3[sub] < 0
        g[sea] = t[sea] = (40, 70, 140)
        pad = lambda a: np.pad(a, ((3, 3), (3, 3), (0, 0)), constant_values=255)  # noqa: E731
        rows.append(np.concatenate([pad(g), pad(t)], 1))
    os.environ.pop("CB7W_ZWARP", None)
    im = np.concatenate(rows, 0).astype(np.uint8)
    Image.fromarray(im).resize((im.shape[1] * 3, im.shape[0] * 3), Image.BILINEAR).save(f"{HERE}/frames/{name}.jpg", quality=80)
    print(name, im.shape, flush=True)


def cmd_run(stem, arm):
    """`cb7r.cmd_run` (build, erode, drain, `cb7.cmd_run`'s line and `cb7r.reads`) with this file's options."""
    cb7r.cmd_run(stem, arm)


def cmd_mutant(name, old, new, *argv):
    """A named literal mutant of this file (`cb7r.cmd_mutant`'s rules: `old` exactly once, a copy beside it run with `argv`
    and deleted in `finally`; the source never edited)."""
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
    dict(run=cmd_run, wread=cmd_wread, lbb5=cmd_lbb5, rockbox=cmd_rockbox, frame=cb7r.cmd_frame, crop=cb7r.cmd_crop, limb=cmd_limb, zcheck=cmd_zcheck,
         zframe=cmd_zframe, zfold=cb7r.cmd_fold, zsurf=cb7r.cmd_surf, mutant=cmd_mutant)[sys.argv[1]](*sys.argv[2:])
