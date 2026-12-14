"""BR-3 and LB-3's bars on the `mrb_belts` harness's field dumps (MRB_FIELDS; stems `<world>_s<seed>_<arm>`, k1 = BR-2's
belts, f1 = k1 with the fold field, `tect.belt_folds`).

One ruler, the mountain-belt study's `measure.py` (MOUNTAIN_BELT_REALISM_STUDY.md section 4), in two masks:
- `study`: `measure.measure` as the study ran it (its belt mask: where the 15 km residual's 10 km RMS is at least 0.35 of
  its p99 on land; the axis every collision margin of 24+ points): B1 coherence, B2 crests per 50 km, B3 ridge p90,
  B4 ridge ends per 100 km, B5 crest spacing, B6 width and B7 slope (the belt profile);
- `fold`: the same B1-B5 with the mask cut to BR-2's fold belt and internal zone (`.zone.u8` 2 and 9: the study's
  "B1-B5 read on fold-belt segments only", section 10.5), on land.
- LB-B4: per LB-1 segment (`.seg.u32`), cross-strike crest spacing at the `fold` mask's stations (the study's
  `cross_strike`, per station) over the competent member at the station (`.tc.f32`, the blend the fold field reads);
  the segment's median ratio, judged 20-35 (27 +- a quarter) for segments with 5 stations or more; and again only on the
  segments whose design wavelength spans at least 4 grid cells (`belt::FOLD_MIN_CELLS`' upper bound; below it the folds
  are faded toward the grid, and what the ruler finds there is the relief stage's spacing, not the folds').

Usage: python -I br3_measure.py <fields_dir> <out_json> [glob]"""
import sys, os, json, glob, math
import numpy as np
from scipy import ndimage as ndi
HERE = os.path.dirname(os.path.abspath(__file__))
os.environ["MBS_FIELDS"] = sys.argv[1]
sys.path.insert(0, os.path.join(HERE, "..", "..", "mountain-belt-study-2026-12-13", "tools"))
import dem, measure

FOLD_ZONES = (2, 9)


def stations(r, theta, coh, mask, res, half_km=25.0, grid_km=10.0):
    """`measure.cross_strike`, per station: (y, x, crest count, spacings km)."""
    st = int(round(grid_km / res)); n = int(round(half_km / res))
    ys, xs = np.mgrid[st // 2:r.shape[0]:st, st // 2:r.shape[1]:st]
    t = np.arange(-n, n + 1)
    out = []
    for y, x in zip(ys.ravel(), xs.ravel()):
        if not mask[y, x] or coh[y, x] < 0.25:
            continue
        c, s = math.cos(theta[y, x]), math.sin(theta[y, x])
        px, py = x + c * t, y + s * t
        if px.min() < 0 or py.min() < 0 or px.max() > r.shape[1] - 1 or py.max() > r.shape[0] - 1:
            continue
        p = ndi.map_coordinates(r, [py, px], order=1)
        rng = np.percentile(p, 95) - np.percentile(p, 5)
        k = measure.crests(p, max(40.0, 0.2 * rng))
        out.append((y, x, len(k), list(np.diff(k) * res)))
    return out


def q(v, p):
    return float(np.percentile(v, p)) if len(v) else float("nan")


def fold_metrics(h, res, mask_extra):
    r = measure.residual(h, res)
    theta, coh = measure.orientation(r, res)
    mask, rms = measure.belt_mask(r, h, res)
    if mask_extra is not None:
        mask = mask_extra & (h > 0)
    st = stations(r, theta, coh, mask, res)
    sp = [s for row in st for s in row[3]]
    counts = [row[2] for row in st]
    L, Wd, A = measure.ridges(r, mask, rms, res)
    return dict(mask_cells=int(mask.sum()), coherence_med=float(np.median(coh[mask])) if mask.any() else float("nan"),
                crests_per_50km_med=q(counts, 50), crests_per_50km_mean=float(np.mean(counts)) if counts else float("nan"),
                spacing_med_km=q(sp, 50), stations=len(st), ridge_n=int(len(L)), ridge_len_p90_km=q(L, 90),
                ridge_ends_per_100km=200.0 * len(L) / max(float(L.sum()), 1e-9)), st


out = {}
for js in sorted(glob.glob(os.path.join(sys.argv[1], (sys.argv[3] if len(sys.argv) > 3 else "*") + ".json"))):
    stem = os.path.basename(js)[:-5]
    h, meta = dem.port(stem)
    h = np.nan_to_num(h.astype(np.float64), nan=0.0)
    res = meta["km"] / meta["gw"]
    gw, gh = meta["gw"], meta["gh"]
    axes = [pl for pl in meta.get("collision", []) if len(pl) >= 24]
    study, _ = measure.measure(h, res, axes, stem)
    rec = dict(study={k: study[k] for k in ("coherence_med", "crests_per_50km_med", "crests_per_50km_mean", "ridge_len_p90_km",
                                             "ridge_ends_per_100km", "spacing_med_km", "belt_width_med_km",
                                             "belt_slope_med_m_per_km", "stations", "belt_rows")})
    zp = os.path.join(sys.argv[1], stem + ".zone.u8")
    if os.path.exists(zp):
        zone = np.fromfile(zp, np.uint8).reshape(gh, gw)
        fm = np.isin(zone, FOLD_ZONES)
        rec["fold_zone_land_cells"] = int((fm & (h > 0)).sum())
        if (fm & (h > 0)).sum() > 1000:
            f, st = fold_metrics(h, res, fm)
            rec["fold"] = f
            tc = np.fromfile(os.path.join(sys.argv[1], stem + ".tc.f32"), "<f4").reshape(gh, gw)
            seg = np.fromfile(os.path.join(sys.argv[1], stem + ".seg.u32"), "<u4").reshape(gh, gw)
            by, cpl = {}, {}
            cell_km = meta["km"] / gw
            for y, x, _, sps in st:
                if sps:
                    by.setdefault(int(seg[y, x]), []).append(float(np.median(sps)) / float(tc[y, x]))
                    # the design wavelength in grid cells (salt ignored: at most 1.15 times more)
                    cpl.setdefault(int(seg[y, x]), []).append(27.0 * float(tc[y, x]) / cell_km)
            rec["lbb4"] = {str(s): dict(n=len(v), ratio_med=float(np.median(v)), cells_per_wavelength=float(np.median(cpl[s])))
                           for s, v in by.items()}
            ok = [v for v in rec["lbb4"].values() if v["n"] >= 5]
            rec["lbb4_segments_judged"] = len(ok)
            rec["lbb4_segments_in_20_35"] = sum(1 for v in ok if 20.0 <= v["ratio_med"] <= 35.0)
            # where the grid draws the folds whole (`belt::FOLD_MIN_CELLS`' upper bound, 4 cells per wavelength)
            drawn = [v for v in ok if v["cells_per_wavelength"] >= 4.0]
            rec["lbb4_drawn_judged"] = len(drawn)
            rec["lbb4_drawn_in_20_35"] = sum(1 for v in drawn if 20.0 <= v["ratio_med"] <= 35.0)
    out[stem] = rec
    s = rec["study"]; f = rec.get("fold", {})
    print(f"{stem}: study coh {s['coherence_med']:.2f} crests {s['crests_per_50km_med']:.1f} p90 {s['ridge_len_p90_km']:.0f} "
          f"ends {s['ridge_ends_per_100km']:.1f} sp {s['spacing_med_km']:.1f} | width {s['belt_width_med_km']:.0f} slope "
          f"{s['belt_slope_med_m_per_km']:.0f} | fold: " + (f"coh {f['coherence_med']:.2f} crests {f['crests_per_50km_med']:.1f} "
          f"p90 {f['ridge_len_p90_km']:.0f} ends {f['ridge_ends_per_100km']:.1f} sp {f['spacing_med_km']:.1f} n {f['stations']}"
          f" | LB-B4 {rec['lbb4_segments_in_20_35']}/{rec['lbb4_segments_judged']} (drawn whole {rec['lbb4_drawn_in_20_35']}/{rec['lbb4_drawn_judged']}) "
          + " ".join(f"{v['ratio_med']:.0f}({v['n']})" for v in rec['lbb4'].values()) if f else "none"), flush=True)
json.dump(out, open(sys.argv[2], "w"), indent=1)
