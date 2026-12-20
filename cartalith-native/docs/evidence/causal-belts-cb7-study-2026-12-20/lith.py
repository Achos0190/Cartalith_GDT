"""CB-7 study: the engine's foreland column and bed stack, ported to Python so the prototype reads the same rock the
engine would (`cartalith_terrain::foreland::column_at` and `beds_at`, `cartalith_noise::hash`).

    python lith.py check <fields dir> <stem>...     # the port against the harness dumps (`.col.u8`, `.seg.u32`)

What. `hash` is `cartalith_noise::hash` (the reference's integer hash, `/ 4294967295`); `column_at_ij` is `column_at`
for a patch's lattice cell `(i, j)` (every attribute is drawn from that cell's hash, so a whole patch shares it);
`segment_at` is the nearest jittered site; `beds_at_ij` is `beds_at`. Constants are the Rust's, copied with their
names. Why: the prototype must cut the stack the engine builds, not a stand-in, and `check` proves the port on every
cell of a dumped world (the column code `2 * detachment + thick` and the patch number).

Must never: read a grid but through `check`; change a value the Rust draws (a port, not a design); be read as engine
code. Nothing here is engine code.
"""
import json
import math
import sys

import numpy as np

PLANET_KM = 40_075.0                  # planet_window::PLANET_KM
PLANET_H_KM = PLANET_KM / 2.0         # foreland::PLANET_H_KM
SEGMENT_KM = 460.0
SEGMENT_JITTER = 0.8
THICK_COVER_KM = (8.0, 12.0)
THIN_COVER_KM = (1.0, 5.0)
BASEMENT_COVER_KM = 2.0
import os
COMP_SCALE = float(os.environ.get("COMP_SCALE", "1"))   # CB-7 review (Ruling LA (z)): LB-1's competent member times this; 1 is the
                                                       # study's draw, `cb7r.py` sets 1.3
COMPETENT_KM = (0.19 * COMP_SCALE, 0.44 * COMP_SCALE)
SALT_LAT_DEG = (10.0, 35.0)
SALT_P_IN_BAND = 0.63
SALT_P_OUTSIDE = 0.23
SALT = 0x0F0E1A2B
CARBONATE_LAT_DEG = 30.0              # geology::CARBONATE_LAT_DEG
DETACHMENT_SHARE = 0.1
WEAK_RATIO_MAX = 2.0
SHALE_DET, SALT_DET, BASEMENT_DET = 0, 1, 2   # the harness's code (`mrb_belts.rs` `column_code`)
# geology::Rock indices
GRANITE, GNEISS, SCHIST, PLATEAU_BASALT, OCEANIC_BASALT, ANDESITE, TUFF, LIMESTONE, SANDSTONE, SHALE, UNCONSOLIDATED = range(11)


def _i32(v):
    """Wrap to a signed 32-bit integer (Rust's `wrapping_add` on i32, and `as i32`)."""
    return ((int(v) + 2 ** 31) % 2 ** 32) - 2 ** 31


def hash2(x, y, s):
    """`cartalith_noise::hash`: `(x*374761393 + y*668265263 + s*362437)` in doubles, ToUint32, xor-shift 13, as i32 times
    1274126177 in doubles, ToUint32, xor-shift 16, over 2^32 - 1."""
    h0 = float(x) * 374761393.0 + float(y) * 668265263.0 + float(s) * 362437.0
    h1 = int(h0) & 0xFFFFFFFF
    h2 = h1 ^ (h1 >> 13)
    h3 = float(_i32(h2)) * 1274126177.0
    h4 = int(h3) & 0xFFFFFFFF
    h5 = h4 ^ (h4 >> 16)
    return h5 / 4294967295.0


def _round(x):
    """Rust's `f64::round` for a positive number (half away from zero)."""
    return math.floor(x + 0.5)


def lattice():
    nx = max(2.0 * _round(PLANET_KM / SEGMENT_KM / 2.0), 2.0)
    ny = max(_round(PLANET_H_KM / SEGMENT_KM), 1.0)
    return int(nx), int(ny), PLANET_KM / nx, PLANET_H_KM / ny


def site(i, j, seed, cw, ch):
    s = _i32(seed ^ SALT)
    jx = (hash2(i, j, s) - 0.5) * SEGMENT_JITTER
    jy = (hash2(i, j, _i32(s + 1)) - 0.5) * SEGMENT_JITTER
    return (i + 0.5 + jx) * cw, (j + 0.5 + jy) * ch


def segment_at(x_km, y_km, seed):
    """(segment, i, j): the nearest site of the 3 x 3 lattice cells round the point, x wrapped, ties to the first."""
    nx, ny, cw, ch = lattice()
    x = x_km % PLANET_KM
    y = min(max(y_km, 0.0), PLANET_H_KM)
    ci, cj = int(math.floor(x / cw)), min(int(math.floor(y / ch)), ny - 1)
    best = (math.inf, 0, 0)
    for dj in (-1, 0, 1):
        j = cj + dj
        if not 0 <= j < ny:
            continue
        for di in (-1, 0, 1):
            iu = ci + di
            i = iu % nx
            sx, sy = site(i, j, seed, cw, ch)
            sx += (iu - i) * cw
            d = (sx - x) ** 2 + (sy - y) ** 2
            if d < best[0]:
                best = (d, i, j)
    _, i, j = best
    return j * nx + i, i, j


def planet_lat_deg(y_km):
    return 90.0 - min(max(y_km, 0.0), PLANET_H_KM) / PLANET_H_KM * 180.0


def column_at_ij(i, j, seed):
    """`column_at` for the patch at lattice cell (i, j): dict(thick, cover_km, det, competent_km, carbonate)."""
    nx, ny, cw, ch = lattice()
    s = _i32(seed ^ SALT)
    draw = lambda k: hash2(i, j, _i32(s + k))  # noqa: E731
    phase = int(hash2(0, 0, _i32(s + 9)) < 0.5)
    thick = (i + j + phase) % 2 == 0
    lo, hi = THICK_COVER_KM if thick else THIN_COVER_KM
    cover = lo + (hi - lo) * draw(2)
    lat = abs(planet_lat_deg(site(i, j, seed, cw, ch)[1]))
    p_salt = SALT_P_IN_BAND if SALT_LAT_DEG[0] <= lat <= SALT_LAT_DEG[1] else SALT_P_OUTSIDE
    if cover < BASEMENT_COVER_KM:
        det = BASEMENT_DET
    elif draw(3) < p_salt:
        det = SALT_DET
    else:
        det = SHALE_DET
    comp = COMPETENT_KM[0] + (COMPETENT_KM[1] - COMPETENT_KM[0]) * draw(4)
    return dict(thick=thick, cover_km=cover, det=det, competent_km=comp, carbonate=lat < CARBONATE_LAT_DEG)


def beds_at_ij(i, j, seed):
    """`beds_at`: (beds top down as [(rock, km)], detachment code, detachment_km). Empty beds on a craton's cover."""
    c = column_at_ij(i, j, seed)
    if c["det"] == BASEMENT_DET:
        return [], c["det"], 0.0
    s = _i32(seed ^ SALT)
    draw = lambda k: hash2(i, j, _i32(s + k))  # noqa: E731
    member = LIMESTONE if c["carbonate"] else SANDSTONE
    det_km = DETACHMENT_SHARE * c["cover_km"]
    members = [c["competent_km"]]
    if c["thick"]:
        members.append(COMPETENT_KM[0] + (COMPETENT_KM[1] - COMPETENT_KM[0]) * draw(11))
    weights = [1.0 + (WEAK_RATIO_MAX - 1.0) * draw(12 + k) for k in range(len(members) + 1)]
    weak_km = c["cover_km"] - det_km - sum(members)
    wsum = sum(weights)
    beds = []
    for k, wt in enumerate(weights):
        beds.append((SHALE, weak_km * wt / wsum))
        if k < len(members):
            beds.append((member, members[k]))
    return beds, c["det"], det_km


def stacks_for(seg, seed):
    """Per unique patch number in `seg` (the harness's `.seg.u32`): its column and bed stack, keyed by patch."""
    nx = lattice()[0]
    out = {}
    for s in np.unique(seg):
        i, j = int(s % nx), int(s // nx)
        out[int(s)] = (column_at_ij(i, j, seed), beds_at_ij(i, j, seed))
    return out


def check(fields, *stems):
    """The port against the dumps: every cell's column code from its dumped patch, and the patch itself on a hashed
    sample of cells (the nearest-site search). Prints one JSON line per world; asserts both match exactly."""
    for stem in stems:
        js = json.load(open(f"{fields}/{stem}.json"))
        gw, gh = js["gw"], js["gh"]
        x0, y0, c = js["frame"]
        seed = int(stem.split("_s")[1].split("_")[0])
        col = np.fromfile(f"{fields}/{stem}.col.u8", np.uint8).reshape(gh, gw)
        seg = np.fromfile(f"{fields}/{stem}.seg.u32", "<u4").reshape(gh, gw)
        st = stacks_for(seg, seed)
        code = {s: 2 * v[0]["det"] + int(v[0]["thick"]) for s, v in st.items()}
        mine = np.vectorize(code.get)(seg)
        bad_col = int((mine != col).sum())
        rng = np.random.default_rng(20261220)
        ys, xs = rng.integers(0, gh, 4000), rng.integers(0, gw, 4000)
        bad_seg = sum(segment_at(x0 + (x + 0.5) * c, y0 + (y + 0.5) * c, seed)[0] != int(seg[y, x]) for y, x in zip(ys, xs))
        print(json.dumps(dict(world=stem, patches=len(st), cells=gw * gh, column_code_mismatch=bad_col, segment_mismatch_of_4000=int(bad_seg))), flush=True)
        assert bad_col == 0 and bad_seg == 0, stem


if __name__ == "__main__":
    {"check": check}[sys.argv[1]](*sys.argv[2:])
