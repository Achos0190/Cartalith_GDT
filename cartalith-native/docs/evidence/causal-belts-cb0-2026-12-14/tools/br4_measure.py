"""Copied from the parked branch `br4-drainage` (`fc4aa26d`, `docs/evidence/mountain-belt-br4-2026-12-14/tools/`) as
`MOUNTAIN_BELT_REALISM_STUDY.md` section 11.5 asks (bar CB-R4); the code is unchanged. CB-0 reads its closed basins, lakes
and front crossings on arms f1 (before) and c0 (after); the gap measures stay unread (no `.gaps.json`).

BR-4's bars on the `mrb_belts` harness's field dumps (`MRB_FIELDS`): per world, arm f1 (BR-3's folds, no gaps) and g1
(f1 with the water gaps, `tect.belt_gaps`).

Per world and arm:
- gaps (g1 only, from `<stem>.gaps.json`): count, the antecedent share, and Hovius's ratio per gap: its section's
  front-to-divide km over the distance from its outlet (the first path cell past the front) to the nearest other
  outlet; the median and the share inside Hovius's 1.91-2.23 band;
- gaps carrying a river at the front: a river-mask cell within one cell of the outlet;
- closed basins inside the belt: the finished height filled by morphological reconstruction (the sea and the map edge
  drain), depressions (filled above height) as 8-connected components; those with any cell in a belt zone (fold belt,
  internal zone, core, retro slope, plateau, basement arches), their count over 25 km^2 (the study's B8) and their
  area inside the belt; the foreland basin reported apart;
- rivers: the river mask's cells times the cell (a length), its 8-connected components (a count), and river
  crossings of the belt front (fold belt or internal zone river cells with a foreland-basin or no-belt river cell
  among their 4 neighbours, clustered 8-connected) per 100 km of front;
- lakes: the water classification's lake cells (2) as a share of land, and their components.

Usage: python -I br4_measure.py <fields_dir> <out.json> [stem filter]"""
import json, os, sys
import numpy as np
from scipy import ndimage as ndi

BELT = [2, 9, 4, 6, 5, 3]   # FOLD_BELT, INTERNAL, CORE, RETRO, PLATEAU, BASEMENT_ARCHES
FRONT_IN = [2, 9]
FRONT_OUT = [1, 0]          # FORELAND_BASIN, NONE


def load(d, stem, ext, dt, shape):
    p = os.path.join(d, f"{stem}.{ext}")
    return np.fromfile(p, dtype=dt).reshape(shape) if os.path.exists(p) else None


def fill(h, sea):
    """Depression fill by reconstruction by erosion: the map edge and the sea are drains."""
    m = np.full(h.shape, np.inf)
    edge = np.zeros(h.shape, bool); edge[0, :] = edge[-1, :] = edge[:, 0] = edge[:, -1] = True
    drain = edge | (h < sea)
    m[drain] = h[drain]
    for _ in range(20000):
        e = ndi.grey_erosion(m, size=(3, 3))
        n = np.maximum(h, e)
        n[drain] = h[drain]
        if np.array_equal(n, m):
            break
        m = n
    return m


def gap_open_share(h, sea, mpu, gaps, rise_m=50.0):
    """The share of gaps whose path, on the finished heights, is open: from its head (an antecedent gap's start where
    it is land, else the path's highest land cell up to the outlet, as `cut_gaps` picks it) to the first sea cell or the
    outlet, it never climbs more than `rise_m` over the lowest height behind it."""
    if not gaps:
        return float("nan")
    hf = h.ravel()
    ok = 0
    for g in gaps:
        p = np.array(g["path"]); v = (hf[p] - sea) * mpu
        upto = v[: g["outlet"] + 1]
        landk = np.flatnonzero(upto >= 0)
        if len(landk) == 0:
            continue
        s = 0 if (g["antecedent"] and v[0] >= 0) else int(landk[np.argmax(upto[landk])])
        seg = v[s: g["outlet"] + 1]
        sea_at = np.flatnonzero(seg < 0)
        if len(sea_at):
            seg = seg[: sea_at[0]]
        if len(seg) and float((seg - np.minimum.accumulate(seg)).max()) <= rise_m:
            ok += 1
    return ok / len(gaps)


def measure(d, stem):
    js = json.load(open(os.path.join(d, f"{stem}.json")))
    gw, gh, km, sea = js["gw"], js["gh"], js["km"], js["sea"]
    cell = km / gw
    sh = (gh, gw)
    h = load(d, stem, "height.f32", "<f4", sh).astype(np.float64)
    z = load(d, stem, "zone.u8", np.uint8, sh)
    r = load(d, stem, "river.u8", np.uint8, sh)
    w = load(d, stem, "water.u8", np.uint8, sh)
    out = dict(stem=stem, cell_km=cell)
    land = h >= sea
    out["land_share"] = float(land.mean())
    if w is not None:
        lake = w == 2
        out["lake_share_of_land"] = float(lake.sum() / max(land.sum(), 1))
        out["lakes"] = int(ndi.label(lake, structure=np.ones((3, 3)))[1])
    if r is not None:
        riv = r > 0
        out["river_cells"] = int(riv.sum())
        out["river_km"] = float(riv.sum() * cell)
        out["rivers"] = int(ndi.label(riv, structure=np.ones((3, 3)))[1])
    if z is None:
        return out
    inb = np.isin(z, BELT)
    out["belt_land_km2"] = float((inb & land).sum() * cell * cell)
    f = fill(h, sea)
    dep = (f - h) > 1e-7
    lab, n = ndi.label(dep, structure=np.ones((3, 3)))
    if n:
        idx = np.arange(1, n + 1)
        area_belt = ndi.sum(inb, lab, idx) * cell * cell
        area_fb = ndi.sum(z == 1, lab, idx) * cell * cell
        area_all = ndi.sum(np.ones_like(lab), lab, idx) * cell * cell
        hit = area_belt > 0
        out["closed_basins_belt_over_25km2"] = int(((area_all > 25.0) & hit).sum())
        out["closed_basin_km2_in_belt"] = float(area_belt.sum())
        out["closed_basin_share_of_belt_land"] = float(area_belt.sum() / max(out["belt_land_km2"], 1e-9))
        out["closed_basins_foreland_over_25km2"] = int(((area_all > 25.0) & (area_fb > 0) & ~hit).sum())
        out["closed_basin_km2_foreland"] = float(area_fb.sum())
    else:
        out.update(closed_basins_belt_over_25km2=0, closed_basin_km2_in_belt=0.0, closed_basin_share_of_belt_land=0.0,
                   closed_basins_foreland_over_25km2=0, closed_basin_km2_foreland=0.0)
    fin = np.isin(z, FRONT_IN); fout = np.isin(z, FRONT_OUT)
    nb_out = np.zeros(sh, bool)
    for ax, s in ((0, 1), (0, -1), (1, 1), (1, -1)):
        nb_out |= np.roll(fout, s, axis=ax)
    front = fin & nb_out & land
    out["front_km"] = float(front.sum() * cell)
    if r is not None:
        riv = r > 0
        rnb = np.zeros(sh, bool)
        for ax, s in ((0, 1), (0, -1), (1, 1), (1, -1)):
            rnb |= np.roll(fout & riv, s, axis=ax)
        cross = fin & riv & rnb
        nc = int(ndi.label(ndi.binary_dilation(cross, np.ones((3, 3))), structure=np.ones((3, 3)))[1])
        out["front_crossings"] = nc
        out["front_crossings_per_100km"] = 100.0 * nc / max(out["front_km"], 1e-9)
    gp = os.path.join(d, f"{stem}.gaps.json")
    sib = os.path.join(d, stem.rsplit("_", 1)[0] + "_g1.gaps.json")
    if stem.endswith("_f1") and os.path.exists(sib):
        # The same paths read on the world without the gaps: how many were open before the cut.
        out["g1_paths_open_share_here"] = gap_open_share(h, sea, js["mpu"], json.load(open(sib)))
    if os.path.exists(gp):
        gaps = json.load(open(gp))
        out["gaps"] = len(gaps)
        if gaps:
            out["antecedent_share"] = sum(g["antecedent"] for g in gaps) / len(gaps)
            outl = np.array([divmod(g["path"][g["outlet"]], gw) for g in gaps], float)  # (y, x)
            ratios = []
            for k, g in enumerate(gaps):
                dd = np.hypot(outl[:, 0] - outl[k, 0], outl[:, 1] - outl[k, 1])
                dd[k] = np.inf
                s = dd.min() * cell
                if np.isfinite(s) and s > 0:
                    ratios.append(g["front_km"] / s)
            if ratios:
                ratios = np.array(ratios)
                out["hovius_ratio_med"] = float(np.median(ratios))
                out["hovius_ratio_p25_p75"] = [float(np.percentile(ratios, 25)), float(np.percentile(ratios, 75))]
                out["hovius_in_band_share"] = float(((ratios >= 1.91) & (ratios <= 2.23)).mean())
            if r is not None:
                riv = r > 0
                carry = 0
                for g in gaps:
                    y, x = divmod(g["path"][g["outlet"]], gw)
                    if riv[max(y - 1, 0):y + 2, max(x - 1, 0):x + 2].any():
                        carry += 1
                out["gaps_with_river_at_outlet"] = carry / len(gaps)
            out["gap_path_km_med"] = float(np.median([len(g["path"]) for g in gaps]) * cell)
            out["gap_open_share"] = gap_open_share(h, sea, js["mpu"], gaps)
    return out


def main():
    d, dst = sys.argv[1], sys.argv[2]
    filt = sys.argv[3] if len(sys.argv) > 3 else ""
    stems = sorted({f[:-5] for f in os.listdir(d) if f.endswith(".json") and not f.endswith(".gaps.json") and filt in f})
    res = [measure(d, s) for s in stems]
    json.dump(res, open(dst, "w"), indent=1)
    for r in res:
        print(" ".join(f"{k}={v:.4g}" if isinstance(v, float) else f"{k}={v}" for k, v in r.items()))


if __name__ == "__main__":
    main()
